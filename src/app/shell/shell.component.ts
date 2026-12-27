import { ChangeDetectorRef, Component, OnDestroy, OnInit, inject } from "@angular/core";
import { RouterLink, RouterLinkActive, RouterOutlet } from "@angular/router";
import { EcService } from "../services/ec.service";
import { Capabilities } from "../models";

@Component({
  selector: "app-shell",
  imports: [RouterOutlet, RouterLink, RouterLinkActive],
  templateUrl: "./shell.component.html",
  styleUrl: "./shell.component.scss",
})
export class ShellComponent implements OnInit, OnDestroy {
  caps: Capabilities | null = null;
  private timer: ReturnType<typeof setInterval> | null = null;
  readonly ec = inject(EcService);
  private readonly cdr = inject(ChangeDetectorRef);

  async ngOnInit() {
    this.ec.caps$.subscribe((caps) => {
      this.caps = caps;
      this.cdr.markForCheck();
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
