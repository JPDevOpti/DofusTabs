// Entrada de la ventana principal.
import { mount } from "svelte";
import "../shared/theme/base.css";
import MainWindow from "./MainWindow.svelte";

mount(MainWindow, { target: document.getElementById("app")! });
