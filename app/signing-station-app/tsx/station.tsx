// The station's screen while it has nothing to sign: what it is, and that it
// has no network.
//
// A screen is a React component built from the kit's parts. Screen Compiler
// turns it into Rust when you build; nothing here runs on the device.
import { Column, Screen, Spacer, Text } from "nowayos:kit";

const GAP = 16;
const EDGE = 32;

export function StationScreen() {
  return (
    <Screen>
      <Column gap={GAP} padding={EDGE}>
        <Text role="title">Signing Station</Text>
        <Text>Sign only what you see.</Text>
        <Spacer />
        <Text id="network" role="heading">No network</Text>
        <Text lines={2}>
          {"This station has no network driver in it: what it signs comes in, and goes out, at the station itself."}
        </Text>
      </Column>
    </Screen>
  );
}
