import * as api from '../api';
import type { Invitation, NearbyMessage, WaitingGame } from '../api';
import { notices } from '../ui/notices.svelte';

/** Between two tries to come back, in milliseconds. */
const RETRY = 2000;

export type State = Extract<NearbyMessage, { kind: 'state' }>;
export type Wish = Exclude<NearbyMessage, { kind: 'state' | 'hello' }>;

/** Who listens to the line. */
interface Table {
  /** For the host: a guest sits down, or comes back. */
  welcome(): Promise<unknown>;
  /** For the host: what the guest wants. */
  hear(wish: Wish): Promise<unknown>;
  /** For the guest: how things are. */
  follow(state: State): Promise<unknown>;
  /** The line broke. Returns whether the game waits for the other one. */
  pause(): boolean;
}

/** The line to a player with another device. The host has the game, the guest only asks. */
export class Nearby {
  role = $state<'host' | 'guest'>();
  invitation = $state.raw<Invitation>();
  /** That others offer in this network. */
  games = $state.raw<WaitingGame[]>([]);
  isConnected = $state(false);
  isJoining = $state(false);
  /** The name of the guest. */
  guest = $state('');
  readonly #table: Table;
  readonly #name: () => string;
  /** One after the other, or a goodbye could be faster than the last word. */
  #queue: Promise<unknown> = Promise.resolve();
  /** What was heard is done in the same order. */
  #heard: Promise<unknown> = Promise.resolve();
  /** Changes whenever older plans no longer matter. */
  #plan = 0;

  constructor(name: () => string, table: Table) {
    this.#name = name;
    this.#table = table;
  }

  /** Yours. Empty if you have not said it. */
  get name(): string {
    return this.#name();
  }

  /** Keeps `games` up to date until the function it returns is called. */
  look = () => {
    let isOver = false;
    const looking = this.#run(() =>
      api.lookNearby((games) => {
        if (!isOver) this.games = games;
      }),
    );
    // Without it, the code and the address still work.
    looking.catch((error) => console.error(error));
    return () => {
      isOver = true;
      this.games = [];
      void this.#run(api.stopLookingNearby);
    };
  };

  /** Waits for a guest. */
  invite = async () => {
    this.leave();
    const plan = this.#plan;
    this.role = 'host';
    const invitation = await notices.attempt(() => this.#run(() => api.inviteNearby(this.name)));
    if (plan !== this.#plan) return;
    this.invitation = invitation;
    if (!invitation) this.role = undefined;
  };

  async join(code: string, address: string) {
    this.leave();
    const plan = this.#plan;
    this.isJoining = true;
    notices.dismiss();
    const isIn = await notices.attempt(async () => {
      await this.#run(() => api.joinNearby(code, address));
      return true;
    });
    if (plan !== this.#plan) return;
    this.isJoining = false;
    if (!isIn) return;
    this.role = 'guest';
    this.#comeBack = () => this.#run(() => api.joinNearby(code, address));
    this.#sayHello();
  }

  send(message: NearbyMessage) {
    void this.#run(() => api.sendNearby(message)).catch((error) => notices.fail(error));
  }

  leave() {
    if (!this.role && !this.isJoining) return;
    this.#plan += 1;
    this.role = undefined;
    this.invitation = undefined;
    this.isConnected = false;
    this.isJoining = false;
    void this.#run(api.leaveNearby);
  }

  hear = (message: NearbyMessage) => {
    this.#heard = this.#heard.then(() => this.#take(message)).catch((error) => notices.fail(error));
  };

  #take(message: NearbyMessage) {
    if (message.kind === 'state') {
      return this.role === 'guest' ? this.#table.follow(message) : undefined;
    }
    if (this.role !== 'host') return;
    if (message.kind !== 'hello') return this.#table.hear(message);
    this.isConnected = true;
    this.guest = message.name;
    return this.#table.welcome();
  }

  /** The host only waits. The guest has to come back. */
  lose = async () => {
    if (!this.role) return;
    this.isConnected = false;
    if (!this.#table.pause()) return this.leave();
    if (this.role !== 'guest') return;
    const plan = this.#plan;
    for (;;) {
      await new Promise((done) => setTimeout(done, RETRY));
      if (plan !== this.#plan) return;
      const isBack = await this.#comeBack().then(
        () => true,
        () => false,
      );
      if (plan !== this.#plan) return;
      if (isBack) return this.#sayHello();
    }
  };

  #comeBack: () => Promise<void> = () => Promise.resolve();

  #sayHello() {
    this.isConnected = true;
    this.send({ kind: 'hello', name: this.name });
  }

  #run<T>(action: () => Promise<T>): Promise<T> {
    const result = this.#queue.then(action);
    this.#queue = result.catch(() => {});
    return result;
  }
}
