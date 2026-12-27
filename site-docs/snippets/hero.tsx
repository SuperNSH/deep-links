import { signal, Text, View } from "nsh";
import { asDeepLinksError, DeepLinks, RouteTable } from "nsh-deep-links";

const links = DeepLinks.platform(
  RouteTable.fromConfig({
    prefixes: ["https://example.com", "myapp://"],
    screens: { Order: { path: "orders/:id", parse: { id: "integer" } } },
  }),
);
const opened = signal("no link");

links.initial().then(
  (link) => link && opened.set(link.route.screen + " " + link.route.params.id),
  (error: unknown) => opened.set(asDeepLinksError(error).code),
);

export function LaunchLink() {
  return (
    <View class="flex-1 p-4">
      <Text>{opened()}</Text>
    </View>
  );
}
