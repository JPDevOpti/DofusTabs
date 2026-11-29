//! Texto Lua de las órdenes que se envían a Hyprland.

const BATCH_PREFIX: &str = "[[BATCH]]";
const ADDRESS_PREFIX: &str = "0x";
const MAX_ADDRESS_DIGITS: usize = 16;
const NUMBERED: [char; 3] = [';', '[', ']'];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct Address(String);

impl Address {
    // Dirección con o sin prefijo, solo hexadecimal
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix(ADDRESS_PREFIX).unwrap_or(text);
        let valid = (1..=MAX_ADDRESS_DIGITS).contains(&digits.len())
            && digits.bytes().all(|digit| digit.is_ascii_hexdigit());
        valid.then(|| Self(format!("{ADDRESS_PREFIX}{}", digits.to_ascii_lowercase())))
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    fn selector(&self) -> String {
        quote(&format!("address:{}", self.0))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PropValue {
    Number(i32),
    Unset,
}

// Cadena Lua entre comillas
pub(crate) fn quote(text: &str) -> String {
    let mut quoted = String::with_capacity(text.len() + 2);
    quoted.push('"');
    for letter in text.chars() {
        match letter {
            '"' | '\\' => quoted.extend(['\\', letter]),
            _ if letter.is_ascii_control() || NUMBERED.contains(&letter) => {
                quoted.push_str(&format!("\\{:03}", u32::from(letter)));
            }
            _ => quoted.push(letter),
        }
    }
    quoted.push('"');
    quoted
}

// Argumento de shell entre comillas simples
pub fn shell_quote(argument: &str) -> String {
    format!("'{}'", argument.replace('\'', r"'\''"))
}

pub(crate) fn float(address: &Address, enable: bool) -> String {
    let action = if enable { "enable" } else { "disable" };
    let window = address.selector();
    format!("hl.dsp.window.float({{action=\"{action}\", window={window}}})")
}

pub(crate) fn resize(address: &Address, width: i32, height: i32) -> String {
    let window = address.selector();
    format!("hl.dsp.window.resize({{x={width}, y={height}, window={window}}})")
}

pub(crate) fn move_to(address: &Address, x: i32, y: i32) -> String {
    let window = address.selector();
    format!("hl.dsp.window.move({{x={x}, y={y}, window={window}}})")
}

pub(crate) fn set_prop(address: &Address, prop: &str, value: PropValue) -> String {
    let (prop, window) = (quote(prop), address.selector());
    let value = match value {
        PropValue::Number(number) => number.to_string(),
        PropValue::Unset => quote("unset"),
    };
    format!("hl.dsp.window.set_prop({{prop={prop}, value={value}, window={window}}})")
}

pub(crate) fn move_to_workspace(address: &Address, workspace: &str) -> String {
    let (workspace, window) = (quote(workspace), address.selector());
    format!("hl.dsp.window.move({{workspace={workspace}, follow=false, window={window}}})")
}

pub(crate) fn raise(address: &Address) -> String {
    let window = address.selector();
    format!("hl.dsp.window.alter_zorder({{mode=\"top\", window={window}}})")
}

// Foco en la ventana con el cursor en su sitio
pub(crate) fn focus(address: &Address) -> String {
    let window = address.selector();
    format!(
        "(function() local at = hl.get_cursor_pos() hl.dispatch(hl.dsp.focus({{window={window}}})) \
         return at and hl.dsp.cursor.move({{x=at.x, y=at.y}}) or hl.dsp.no_op() end)()"
    )
}

// Petición que registra un atajo en una variable global
pub(crate) fn bind(global: &str, key: &str, command: &str, description: &str) -> String {
    let (key, command, description) = (quote(key), quote(command), quote(description));
    format!(
        "/eval _G.{global} = hl.bind({key}, hl.dsp.exec_cmd({command}), {{ description = {description} }})"
    )
}

// Petición que quita el atajo de una variable global
pub(crate) fn unbind(global: &str) -> String {
    format!(
        "/eval if _G.{global} then pcall(function() _G.{global}:remove() end) _G.{global} = nil end"
    )
}

// Varias órdenes en una sola petición
pub(crate) fn batch(orders: &[String]) -> String {
    let requests: Vec<String> = orders
        .iter()
        .map(|order| format!("/dispatch {order}"))
        .collect();
    format!("{BATCH_PREFIX}{}", requests.join(" ; "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address() -> Address {
        Address::parse("0x55b07abb67b0").expect("valid address")
    }

    #[test]
    fn accepts_an_address_with_or_without_prefix() {
        assert_eq!(address().as_str(), "0x55b07abb67b0");
        let bare = Address::parse("55B07C8D9880").expect("valid address");
        assert_eq!(bare.as_str(), "0x55b07c8d9880");
    }

    #[test]
    fn rejects_an_address_that_is_not_hexadecimal() {
        for text in [
            "",
            "0x",
            "0x55b0\"})",
            "55b0 ; /dispatch x",
            "address:0x55b0",
            "0x55b07abb67b055b07abb67b0",
        ] {
            assert_eq!(Address::parse(text), None, "{text}");
        }
    }

    #[test]
    fn quotes_text_that_tries_to_leave_the_string() {
        assert_eq!(quote("plain text"), r#""plain text""#);
        assert_eq!(quote(r#"a"}) os.exit() --\"#), r#""a\"}) os.exit() --\\""#);
        assert_eq!(
            quote("x ; /dispatch y\n[[z]]\0"),
            r#""x \059 /dispatch y\010\091\091z\093\093\000""#
        );
        assert_eq!(quote("año ñ"), "\"año ñ\"");
    }

    #[test]
    fn quotes_a_shell_argument() {
        assert_eq!(shell_quote("/opt/Dofus Tabs/app"), "'/opt/Dofus Tabs/app'");
        assert_eq!(shell_quote("it's; rm -rf ~"), r"'it'\''s; rm -rf ~'");
    }

    #[test]
    fn writes_the_float_orders() {
        assert_eq!(
            float(&address(), true),
            r#"hl.dsp.window.float({action="enable", window="address:0x55b07abb67b0"})"#
        );
        assert_eq!(
            float(&address(), false),
            r#"hl.dsp.window.float({action="disable", window="address:0x55b07abb67b0"})"#
        );
    }

    #[test]
    fn writes_the_geometry_orders() {
        assert_eq!(
            resize(&address(), 333, 217),
            r#"hl.dsp.window.resize({x=333, y=217, window="address:0x55b07abb67b0"})"#
        );
        assert_eq!(
            move_to(&address(), 1234, -1567),
            r#"hl.dsp.window.move({x=1234, y=-1567, window="address:0x55b07abb67b0"})"#
        );
    }

    #[test]
    fn writes_the_prop_orders() {
        assert_eq!(
            set_prop(&address(), "border_size", PropValue::Number(0)),
            r#"hl.dsp.window.set_prop({prop="border_size", value=0, window="address:0x55b07abb67b0"})"#
        );
        assert_eq!(
            set_prop(&address(), "no_shadow", PropValue::Unset),
            r#"hl.dsp.window.set_prop({prop="no_shadow", value="unset", window="address:0x55b07abb67b0"})"#
        );
    }

    #[test]
    fn writes_the_workspace_order_without_following() {
        assert_eq!(
            move_to_workspace(&address(), "special:dofustabs"),
            r#"hl.dsp.window.move({workspace="special:dofustabs", follow=false, window="address:0x55b07abb67b0"})"#
        );
    }

    #[test]
    fn quotes_a_hostile_workspace_name() {
        assert_eq!(
            move_to_workspace(&address(), r#"name:x"}) ; /dispatch hl.dsp.exit() --"#),
            r#"hl.dsp.window.move({workspace="name:x\"}) \059 /dispatch hl.dsp.exit() --", follow=false, window="address:0x55b07abb67b0"})"#
        );
    }

    #[test]
    fn writes_the_stacking_and_focus_orders() {
        assert_eq!(
            raise(&address()),
            r#"hl.dsp.window.alter_zorder({mode="top", window="address:0x55b07abb67b0"})"#
        );
        assert_eq!(
            focus(&address()),
            concat!(
                r#"(function() local at = hl.get_cursor_pos() "#,
                r#"hl.dispatch(hl.dsp.focus({window="address:0x55b07abb67b0"})) "#,
                r#"return at and hl.dsp.cursor.move({x=at.x, y=at.y}) or hl.dsp.no_op() end)()"#
            )
        );
    }

    #[test]
    fn writes_the_bind_order() {
        assert_eq!(
            bind(
                "dofustabs_bind_next",
                "F2",
                "/usr/bin/app --send next",
                "DofusTabs: cuenta siguiente"
            ),
            r#"/eval _G.dofustabs_bind_next = hl.bind("F2", hl.dsp.exec_cmd("/usr/bin/app --send next"), { description = "DofusTabs: cuenta siguiente" })"#
        );
    }

    #[test]
    fn quotes_a_hostile_shell_command_in_a_bind() {
        assert_eq!(
            bind("g", "F2", r#"app "$HOME"; echo \ ")) os.exit()"#, "d"),
            r#"/eval _G.g = hl.bind("F2", hl.dsp.exec_cmd("app \"$HOME\"\059 echo \\ \")) os.exit()"), { description = "d" })"#
        );
    }

    #[test]
    fn writes_the_unbind_order() {
        assert_eq!(
            unbind("dofustabs_bind_next"),
            "/eval if _G.dofustabs_bind_next then pcall(function() _G.dofustabs_bind_next:remove() end) _G.dofustabs_bind_next = nil end"
        );
    }

    #[test]
    fn joins_orders_into_one_batch() {
        let orders = [float(&address(), true), raise(&address())];
        assert_eq!(
            batch(&orders),
            concat!(
                r#"[[BATCH]]/dispatch hl.dsp.window.float({action="enable", window="address:0x55b07abb67b0"})"#,
                r#" ; /dispatch hl.dsp.window.alter_zorder({mode="top", window="address:0x55b07abb67b0"})"#
            )
        );
    }
}
