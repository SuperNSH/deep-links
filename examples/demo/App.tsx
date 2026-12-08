import { mount, signal, Text, View } from "nsh";
import { DeepLinks, DeepLinksError, RouteTable } from "nsh-deep-links";
import { memoryBackend } from "nsh-deep-links/memory";

const backend = memoryBackend();
backend.setWebLinkKind("universal");
const links = new DeepLinks(
  backend,
  RouteTable.fromConfig({
    prefixes: ["https://example.com", "myapp://"],
    screens: {
      Order: { path: "orders/:id", parse: { id: "integer" } },
      Chat: "chat/:author",
    },
  }),
);

const status = signal("ready");
const history = signal<string[]>([]);

function codeOf(error: unknown): string {
  return error instanceof DeepLinksError ? error.code : "unknown error";
}

function open(url: string): void {
  status.set(`waiting for ${url}`);
  links.next().then(
    (link) => {
      status.set(`${link.kind} · ${link.route.screen}`);
      history.set([
        `${link.url} -> ${link.route.screen} ${JSON.stringify(link.route.params)}`,
        ...history(),
      ]);
    },
    (error: unknown) => status.set(codeOf(error)),
  );
  backend.deliver(url);
}

function App() {
  return (
    <View class="flex-1 gap-3 p-4">
      <Text testID="title" class="text-foreground">nsh-deep-links demo</Text>
      <Text testID="status" class="text-foreground">{status()}</Text>
      <Text testID="custom" role="button" onPress={() => open("myapp://orders/42")} class="rounded-(--radius) bg-muted px-3 py-2">
        Open myapp://orders/42
      </Text>
      <Text testID="universal" role="button" onPress={() => open("https://example.com/chat/jane")} class="rounded-(--radius) bg-muted px-3 py-2">
        Open https://example.com/chat/jane
      </Text>
      <Text testID="unclaimed" role="button" onPress={() => open("other://orders/42")} class="rounded-(--radius) bg-muted px-3 py-2">
        Open other://orders/42
      </Text>
      <Text class="text-foreground">Opened</Text>
      <View class="gap-1">
        {history().map((line) => (
          <Text class="text-foreground">{line}</Text>
        ))}
      </View>
    </View>
  );
}

mount(App);
