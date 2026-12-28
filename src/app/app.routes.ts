import { Routes } from "@angular/router";
import { ShellComponent } from "./shell/shell.component";
import { OverviewComponent } from "./pages/overview/overview.component";
import { FansComponent } from "./pages/fans/fans.component";
import { BatteryPageComponent } from "./pages/battery/battery-page.component";
import { KeyboardPageComponent } from "./pages/keyboard/keyboard-page.component";
import { UsbcComponent } from "./pages/usbc/usbc.component";
import { DiagnosticsPageComponent } from "./pages/diagnostics/diagnostics-page.component";
import { SettingsPageComponent } from "./pages/settings/settings-page.component";

export const routes: Routes = [
  {
    path: "",
    component: ShellComponent,
    children: [
      { path: "", component: OverviewComponent },
      { path: "fans", component: FansComponent },
      { path: "power", component: BatteryPageComponent },
      { path: "battery", redirectTo: "power", pathMatch: "full" },
      { path: "keyboard", component: KeyboardPageComponent },
      { path: "usbc", component: UsbcComponent },
      { path: "diagnostics", component: DiagnosticsPageComponent },
      { path: "settings", component: SettingsPageComponent },
    ],
  },
];
