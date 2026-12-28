import { mount, signal, Text, View } from "nsh";
import { DeepLinks, DeepLinksError, type Link, listenForAddressMoves, registerWebScheme, RouteTable } from "nsh-deep-links";

const routes = RouteTable.fromConfig({
  prefixes: ["https://example.com", "myapp://"],
  screens: { Order: "orders/:id" },
});
const links = DeepLinks.platform(routes);
const other = DeepLinks.platform(routes);
const stopped = DeepLinks.platform(routes);

const next = signal("next -");
const second = signal("second -");
const early = signal("early -");
const brief = signal("brief -");
const web = signal("web -");
const moves = signal("moves -");

function codeOf(error: unknown): string {
  return error instanceof DeepLinksError ? error.code : String(error);
}

function show(label: string, out: typeof next, answer: Promise<Link>): void {
  answer.then(
    (link) => out.set(`${label} ${link.kind} ${link.url}`),
    (error: unknown) => out.set(`${label} ${codeOf(error)}`),
  );
}

function register(): void {
  try {
    registerWebScheme("myapp");
  } catch (error) {
    web.set(`web ${codeOf(error)} ${error instanceof DeepLinksError ? error.detail : ""}`);
  }
}

function listen(): void {
  try {
    listenForAddressMoves();
  } catch (error) {
    moves.set(`moves ${codeOf(error)}`);
  }
}

function stopAtOnce(): void {
  show("early", early, stopped.next());
  stopped.stop();
}

function Button(props: { id: string; onPress: () => void }) {
  return (
    <Text testID={props.id} role="button" onPress={props.onPress} class="px-3 py-2">
      {props.id}
    </Text>
  );
}

function App() {
  return (
    <View class="flex-1 gap-3 p-4">
      <Text class="text-foreground">{next()}</Text>
      <Text class="text-foreground">{second()}</Text>
      <Text class="text-foreground">{early()}</Text>
      <Text class="text-foreground">{brief()}</Text>
      <Text class="text-foreground">{web()}</Text>
      <Text class="text-foreground">{moves()}</Text>
      <Button id="next" onPress={() => show("next", next, links.next())} />
      <Button id="second" onPress={() => show("second", second, other.next())} />
      <Button id="early" onPress={stopAtOnce} />
      <Button id="brief" onPress={() => show("brief", brief, links.nextWithin(50))} />
      <Button id="web" onPress={register} />
      <Button id="moves" onPress={listen} />
    </View>
  );
}

mount(App);
