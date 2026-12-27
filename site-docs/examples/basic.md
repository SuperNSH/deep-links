---
title: Try a link
summary: A screen that sends links through the memory backend and shows where each one lands.
---

## The screen

The memory backend lets you press a button to deliver a link, so this runs on any target.

```tsx
import { mount, signal, Text, View } from "nsh";
import { asDeepLinksError, DeepLinks, RouteTable } from "nsh-deep-links";
import { memoryBackend } from "nsh-deep-links/memory";

const backend = memoryBackend();
const links = new DeepLinks(
  backend,
  RouteTable.fromConfig({
    prefixes: ["myapp://"],
    screens: { Order: { path: "orders/:id", parse: { id: "integer" } } },
  }),
);
const message = signal("no link yet");

function send(url: string) {
  links.next().then(
    (link) => message.set(link.route.screen + " " + link.route.params.id),
    (error: unknown) => message.set(asDeepLinksError(error).code),
  );
  backend.deliver(url);
}

export function LinkScreen() {
  return (
    <View class="flex-1 gap-3 p-4">
      <Text>{message()}</Text>
      <Text role="button" onPress={() => send("myapp://orders/42")}>Open an order</Text>
      <Text role="button" onPress={() => send("other://orders/42")}>Open an unknown scheme</Text>
    </View>
  );
}

mount(LinkScreen);
```

The first button shows `Order 42`. The second shows `ERR_DEEP_LINKS_DISALLOWED_SCHEME`. For a longer version, see the [demo app](https://github.com/SuperNSH/deep-links/blob/master/examples/demo/App.tsx).
