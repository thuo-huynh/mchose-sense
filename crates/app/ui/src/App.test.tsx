import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { App } from "./App";
import { demoSnapshot, fakeBackend } from "./fake-backend";

function open() {
  const backend = fakeBackend(demoSnapshot());
  render(<App backend={backend} />);
  return backend;
}

test("shows the mouse and its current settings", async () => {
  open();
  expect(await screen.findByRole("heading", { name: "A5 V2 Ultra" })).toBeInTheDocument();
  expect(screen.getByText("800 DPI")).toBeInTheDocument();
  expect(screen.getByText("Chưa kết nối")).toBeInTheDocument();
});

test("changing the polling rate asks the app to change it", async () => {
  const backend = open();
  await userEvent.click(await screen.findByRole("radio", { name: "4000" }));
  expect(backend.acted).toContainEqual({ type: "pollingRate", hz: 4000 });
  expect(await screen.findByText("4000 Hz")).toBeInTheDocument();
});

test("says when nothing could be written to the mouse", async () => {
  open();
  await userEvent.click(await screen.findByRole("switch", { name: "Angle Snapping" }));
  await waitFor(() => expect(screen.getByText(/giao thức của chuột chưa được capture/)).toBeInTheDocument());
});

test("switches to the dark look", async () => {
  open();
  await userEvent.click(await screen.findByRole("radio", { name: "Tối" }));
  expect(document.documentElement).toHaveClass("dark");
});
