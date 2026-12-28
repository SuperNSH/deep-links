import { mount, signal, Text, View } from "nsh";
import { DeepLinks, DeepLinksError, type Link, RouteTable } from "nsh-deep-links";

const links = DeepLinks.platform(
  RouteTable.fromConfig({
    prefixes: ["https://example.com", "https://supernsh.github.io/deep-links", "deeplinks-demo://"],
    screens: {
      Home: "",
      Order: { path: "orders/:id", parse: { id: "integer" } },
      Chat: "chat/:author",
    },
  }),
);

const status = signal("listening for links");
const history = signal<string[]>([]);

function codeOf(error: unknown): string {
  return error instanceof DeepLinksError ? error.code : "unknown error";
}

function show(how: string, link: Link): void {
  status.set(`${link.kind} · ${link.route.screen}`);
  history.set([`${how}: ${link.url} -> ${link.route.screen} ${JSON.stringify(link.route.params)}`, ...history()]);
}

function route(url: string): void {
  try {
    show("routed", links.resolve(url));
  } catch (error) {
    status.set(codeOf(error));
  }
}

async function listen(): Promise<void> {
  try {
    const first = await links.initial();
    if (first !== null) show("started with", first);
  } catch (error) {
    status.set(codeOf(error));
  }
  for (;;) {
    try {
      show("opened", await links.next());
    } catch (error) {
      const code = codeOf(error);
      status.set(code);
      if (code === "ERR_DEEP_LINKS_BUSY" || code === "ERR_DEEP_LINKS_CANCELLED" || code === "ERR_DEEP_LINKS_BACKEND" || code === "ERR_DEEP_LINKS_UNSUPPORTED_PLATFORM") {
        return;
      }
    }
  }
}

function Button(props: { id: string; url: string }) {
  return (
    <Text testID={props.id} role="button" onPress={() => route(props.url)} class="rounded-(--radius) bg-muted px-3 py-2">
      Route {props.url}
    </Text>
  );
}

function App() {
  return (
    <View class="flex-1 gap-3 p-4">
      <Text testID="title" class="text-foreground">nsh-deep-links demo</Text>
      <Text testID="status" class="text-foreground">{status()}</Text>
      <Text class="text-foreground">Open a deeplinks-demo://orders/42 link on this device, or try a route:</Text>
      <Button id="custom" url="deeplinks-demo://orders/42" />
      <Button id="web" url="https://example.com/chat/jane" />
      <Button id="unclaimed" url="other://orders/42" />
      <Text class="text-foreground">Links</Text>
      <View class="gap-1">
        {history().map((line) => (
          <Text class="text-foreground">{line}</Text>
        ))}
      </View>
    </View>
  );
}

listen();
mount(App);
