import { Routes } from "@angular/router";
import { ShellComponent } from "./shell/shell.component";
import { OverviewComponent } from "./pages/overview/overview.component";
import { FansComponent } from "./pages/fans/fans.component";
import { BatteryPageComponent } from "./pages/battery/battery-page.component";
import { PowerPageComponent } from "./pages/power/power-page.component";
import { KeyboardPageComponent } from "./pages/keyboard/keyboard-page.component";
import { UsbcComponent } from "./pages/usbc/usbc.component";
import { DiagnosticsPageComponent } from "./pages/diagnostics/diagnostics-page.component";
import { SettingsPageComponent } from "./pages/settings/settings-page.component";
import { AboutPageComponent } from "./pages/about/about-page.component";

export const routes: Routes = [
  {
    path: "",
    component: ShellComponent,
    children: [
      { path: "", component: OverviewComponent },
      { path: "fans", component: FansComponent },
      { path: "battery", component: BatteryPageComponent },
      { path: "power", component: PowerPageComponent },
      { path: "keyboard", component: KeyboardPageComponent },
      { path: "usbc", component: UsbcComponent },
      { path: "diagnostics", component: DiagnosticsPageComponent },
      { path: "settings", component: SettingsPageComponent },
      { path: "about", component: AboutPageComponent },
    ],
  },
];
