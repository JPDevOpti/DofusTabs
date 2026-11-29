// Entrada de la ventana de novedades.
import { mount } from "svelte";
import "../shared/theme/base.css";
import ChangelogWindow from "./ChangelogWindow.svelte";

mount(ChangelogWindow, { target: document.getElementById("app")! });
