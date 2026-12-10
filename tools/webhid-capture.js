// Paste into the DevTools console of M HUB Web (https://www.mchose.com.cn/#/)
// BEFORE you change any setting. It logs every HID report the page sends to and
// receives from the mouse, so we can learn the protocol without USB sniffing.
//
//   mchoseMark("dpi stage 2 = 1600")   // label what you are about to do
//   ...change that one setting in M HUB...
//   mchoseDump()                        // copies the whole log (JSON) to the clipboard
//
// Save the result as fixtures/captures/<model>/<what>.json in this repo.
(() => {
  const log = [];
  const toHex = (data) => {
    const u8 = data instanceof ArrayBuffer
      ? new Uint8Array(data)
      : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
    return Array.from(u8, (b) => b.toString(16).padStart(2, "0")).join(" ");
  };
  const devName = (d) =>
    `${d.vendorId.toString(16).padStart(4, "0")}:${d.productId.toString(16).padStart(4, "0")}`;
  const record = (entry) => {
    log.push({ t: Date.now(), ...entry });
    console.log(entry.dir === "out" ? "→" : "←", entry.kind, "id", entry.id, entry.bytes);
  };
  const P = HIDDevice.prototype;

  for (const name of ["sendReport", "sendFeatureReport"]) {
    const orig = P[name];
    P[name] = function (reportId, data) {
      record({ dir: "out", kind: name, dev: devName(this), id: reportId, bytes: toHex(data) });
      return orig.call(this, reportId, data);
    };
  }

  const origReceive = P.receiveFeatureReport;
  P.receiveFeatureReport = async function (reportId) {
    const view = await origReceive.call(this, reportId);
    record({ dir: "in", kind: "receiveFeatureReport", dev: devName(this), id: reportId, bytes: toHex(view) });
    return view;
  };

  const wrapInput = (device, handler) => (ev) => {
    record({ dir: "in", kind: "inputreport", dev: devName(device), id: ev.reportId, bytes: toHex(ev.data) });
    return handler && handler.call(device, ev);
  };
  const origAdd = P.addEventListener;
  P.addEventListener = function (type, handler, opts) {
    if (type === "inputreport" && typeof handler === "function") {
      return origAdd.call(this, type, wrapInput(this, handler), opts);
    }
    return origAdd.call(this, type, handler, opts);
  };
  const desc = Object.getOwnPropertyDescriptor(P, "oninputreport");
  if (desc && desc.set) {
    Object.defineProperty(P, "oninputreport", {
      configurable: true,
      get() { return desc.get.call(this); },
      set(handler) { desc.set.call(this, wrapInput(this, handler)); },
    });
  }

  window.mchoseMark = (label) => { log.push({ t: Date.now(), mark: label }); console.log("===", label); };
  window.mchoseDump = () => {
    copy(JSON.stringify(log, null, 1));
    console.log(`Đã copy ${log.length} dòng log vào clipboard`);
  };
  console.log("mchose capture đã bật. Dùng mchoseMark(\"...\") trước mỗi thao tác, mchoseDump() để copy log.");
})();
