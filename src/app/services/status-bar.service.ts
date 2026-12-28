import { Injectable, NgZone, inject } from "@angular/core";
import { BehaviorSubject } from "rxjs";

export type StatusKind = "error" | "info" | "";

export interface StatusMessage {
  text: string;
  kind: StatusKind;
}

@Injectable({ providedIn: "root" })
export class StatusBarService {
  readonly message$ = new BehaviorSubject<StatusMessage>({ text: "", kind: "" });
  private readonly zone = inject(NgZone);

  error(text: string) {
    this.publish(text, "error");
  }

  info(text: string) {
    this.publish(text, "info");
  }

  clear() {
    this.publish("", "");
  }

  private publish(text: string, kind: StatusKind) {
    this.zone.run(() => this.message$.next({ text, kind }));
  }
}
