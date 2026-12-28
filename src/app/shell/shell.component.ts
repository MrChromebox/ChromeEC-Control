import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { NavigationStart, Router, RouterLink, RouterLinkActive, RouterOutlet } from "@angular/router";
import { EcService } from "../services/ec.service";
import { StatusBarService, StatusMessage } from "../services/status-bar.service";
import { Capabilities } from "../models";

@Component({
  selector: "app-shell",
  imports: [RouterOutlet, RouterLink, RouterLinkActive],
  templateUrl: "./shell.component.html",
  styleUrl: "./shell.component.scss",
})
export class ShellComponent implements OnInit, OnDestroy {
  caps: Capabilities | null = null;
  status: StatusMessage = { text: "", kind: "" };
  private timer: ReturnType<typeof setInterval> | null = null;
  readonly ec = inject(EcService);
  private readonly statusBar = inject(StatusBarService);
  private readonly router = inject(Router);
  private readonly cdr = inject(ChangeDetectorRef);

  get statusText(): string {
    return this.status.text || this.ec.error;
  }

  get statusKind(): string {
    if (this.status.text) {
      return this.status.kind;
    }
    return this.ec.error ? "error" : "";
  }

  async ngOnInit() {
    this.ec.caps$.subscribe((caps) => {
      this.caps = caps;
      this.cdr.markForCheck();
    });
    this.statusBar.message$.subscribe((status) => {
      this.status = status;
      this.cdr.markForCheck();
    });
    this.router.events.subscribe((event) => {
      if (event instanceof NavigationStart) {
        this.statusBar.clear();
      }
    });
    this.caps = await this.ec.refreshCaps();
    await this.ec.poll();
    this.cdr.detectChanges();
    this.timer = setInterval(() => {
      void this.ec.poll().then(() => this.cdr.markForCheck());
    }, 1000);
  }

  ngOnDestroy() {
    if (this.timer) {
      clearInterval(this.timer);
    }
  }
}
