import { mount, signal, Text, UrlScheme, View } from "nsh";
import { DeepLinks, DeepLinksError, type Link, listenForAddressMoves, RouteTable } from "nsh-deep-links";

const links = DeepLinks.platform(
  RouteTable.fromConfig({
    prefixes: ["https://example.com", "nshlinks://", "web+shop://", "http://127.0.0.1:8765"],
    screens: {
      Home: "",
      Order: { path: "orders/:id", parse: { id: "integer" } },
    },
  }),
);
const last = signal("starting");

function say(line: string): void {
  console.log(`NSH_LINKS_E2E ${line}`);
  last.set(line);
}

function describe(link: Link): string {
  return `${link.kind} ${link.url}`;
}

function codeOf(error: unknown): string {
  return error instanceof DeepLinksError ? error.code : String(error);
}

function listenForMoves(): void {
  if (UrlScheme.url()?.includes("moves=off") === true) return;
  try {
    listenForAddressMoves();
  } catch (error) {
    say(`moves ${codeOf(error)}`);
  }
}

async function run(): Promise<void> {
  listenForMoves();
  try {
    const first = await links.initial();
    say(`initial ${first === null ? "-" : describe(first)}`);
  } catch (error) {
    say(`initial ${codeOf(error)}`);
  }
  say("listening");
  for (;;) {
    try {
      say(`next ${describe(await links.next())}`);
    } catch (error) {
      say(`failed ${codeOf(error)}`);
      return;
    }
  }
}

UrlScheme.on("change", (change) => say(`own ${change.url}`));
run();

mount(() => (
  <View class="flex-1 items-center justify-center bg-background">
    <Text class="text-foreground">{last()}</Text>
  </View>
));
