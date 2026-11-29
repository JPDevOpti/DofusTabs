// Entrada de la ventana de configuración.
import { mount } from "svelte";
import "../shared/theme/base.css";
import SettingsWindow from "./SettingsWindow.svelte";

mount(SettingsWindow, { target: document.getElementById("app")! });
