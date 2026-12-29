import { ChangeDetectorRef, Component, OnInit, inject } from "@angular/core";
import { invoke } from "@tauri-apps/api/core";
import { getVersion } from "@tauri-apps/api/app";
import { StatusBarService } from "../../services/status-bar.service";

const FALLBACK_VERSION = "4.0.0";

@Component({
  selector: "app-about-page",
  templateUrl: "./about-page.component.html",
  styleUrl: "./about-page.component.scss",
})
export class AboutPageComponent implements OnInit {
  readonly name = "ChromeEC Control";
  readonly releasesUrl = "https://github.com/MrChromebox/ChromeEC-Control/releases";
  readonly issuesUrl = "https://github.com/MrChromebox/ChromeEC-Control/issues";
  readonly forumsUrl = "https://forum.chrultrabook.com/";
  readonly upstreamUrl = "https://github.com/death7654/Chrultrabook-Tools";
  version = FALLBACK_VERSION;
  gitDescribe = "";

  private readonly statusBar = inject(StatusBarService);
  private readonly cdr = inject(ChangeDetectorRef);

  async ngOnInit() {
    try {
      this.version = (await getVersion()) || FALLBACK_VERSION;
    } catch {
      this.version = FALLBACK_VERSION;
    }
    try {
      this.gitDescribe = (await invoke<string>("get_git_describe")) || "";
    } catch {
      this.gitDescribe = "";
    }
    this.cdr.detectChanges();
  }

  async open(event: Event, url: string) {
    event.preventDefault();
    this.statusBar.clear();
    try {
      await invoke("open_url", { url });
    } catch {
      window.open(url, "_blank", "noopener,noreferrer");
    }
  }
}
