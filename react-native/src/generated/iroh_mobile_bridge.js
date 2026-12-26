var __defProp = Object.defineProperty;
var __getOwnPropDesc = Object.getOwnPropertyDescriptor;
var __getOwnPropNames = Object.getOwnPropertyNames;
var __hasOwnProp = Object.prototype.hasOwnProperty;
var __export = (target, all) => {
  for (var name in all)
    __defProp(target, name, { get: all[name], enumerable: true });
};
var __copyProps = (to, from, except, desc) => {
  if (from && typeof from === "object" || typeof from === "function") {
    for (let key of __getOwnPropNames(from))
      if (!__hasOwnProp.call(to, key) && key !== except)
        __defProp(to, key, { get: () => from[key], enumerable: !(desc = __getOwnPropDesc(from, key)) || desc.enumerable });
  }
  return to;
};
var __toCommonJS = (mod) => __copyProps(__defProp({}, "__esModule", { value: true }), mod);

// src/generated/iroh_mobile_bridge.ts
var iroh_mobile_bridge_exports = {};
__export(iroh_mobile_bridge_exports, {
  EndpointStartOptions: () => EndpointStartOptions,
  IrohBridgeError: () => IrohBridgeError,
  IrohBridgeError_Tags: () => IrohBridgeError_Tags,
  TcpForwarderInfo: () => TcpForwarderInfo,
  TcpForwarderOptions: () => TcpForwarderOptions,
  TcpForwarderStats: () => TcpForwarderStats,
  acceptObservedAddress: () => acceptObservedAddress,
  bridgeVersion: () => bridgeVersion,
  close: () => close,
  connect: () => connect,
  connectTarget: () => connectTarget,
  default: () => iroh_mobile_bridge_default,
  dialDiagnostics: () => dialDiagnostics,
  echoRoundtrip: () => echoRoundtrip,
  isRunning: () => isRunning,
  isStreamOpen: () => isStreamOpen,
  nextMessage: () => nextMessage,
  nodeId: () => nodeId,
  nodeIdHex: () => nodeIdHex,
  peerPath: () => peerPath,
  send: () => send,
  start: () => start,
  startTcpForwarder: () => startTcpForwarder,
  startWithOptions: () => startWithOptions,
  stop: () => stop,
  stopTcpForwarder: () => stopTcpForwarder,
  tcpForwarderStats: () => tcpForwarderStats
});
module.exports = __toCommonJS(iroh_mobile_bridge_exports);

// src/generated/iroh_mobile_bridge-ffi.ts
var getter = () => globalThis.NativeIrohMobileBridge;
var iroh_mobile_bridge_ffi_default = getter;

// src/generated/iroh_mobile_bridge.ts
var import_core = require("@ubjs/core");
var uniffiCaller = new import_core.UniffiRustCaller(() => ({ code: 0 }));
var uniffiIsDebug = (
  // @ts-ignore -- The process global might not be defined
  typeof process !== "object" || // @ts-ignore -- The process global might not be defined
  process?.env?.NODE_ENV !== "production" || false
);
async function acceptObservedAddress(nodeId2, alpn, address, asyncOpts_) {
  const __stack = uniffiIsDebug ? new Error().stack : void 0;
  try {
    return await (0, import_core.uniffiRustCallAsync)(
      /*rustCaller:*/
      uniffiCaller,
      /*rustFutureFunc:*/
      () => {
        return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_accept_observed_address(
          FfiConverterString.lower(nodeId2, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
          FfiConverterString.lower(alpn, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
          FfiConverterString.lower(address, iroh_mobile_bridge_ffi_default().rustbuffer_alloc)
        );
      },
      /*pollFunc:*/
      iroh_mobile_bridge_ffi_default().ubrn_ffi_iroh_mobile_bridge_rust_future_poll_i8,
      /*cancelFunc:*/
      iroh_mobile_bridge_ffi_default().ubrn_ffi_iroh_mobile_bridge_rust_future_cancel_i8,
      /*completeFunc:*/
      iroh_mobile_bridge_ffi_default().ubrn_ffi_iroh_mobile_bridge_rust_future_complete_i8,
      /*freeFunc:*/
      iroh_mobile_bridge_ffi_default().ubrn_ffi_iroh_mobile_bridge_rust_future_free_i8,
      // Async returns always go through the JS-side converter: the
      // FFI symbol returns the future handle (u64), and the user-level
      // RustBuffer comes back via the shared `rust_future_complete_*`
      // export. The bytes the runtime hands back must be deserialized
      // here using the per-callable return-type converter.
      /*liftFunc:*/
      import_core.FfiConverterBool.lift.bind(import_core.FfiConverterBool),
      /*liftString:*/
      FfiConverterString.lift.bind(FfiConverterString),
      /*asyncOpts:*/
      asyncOpts_
    );
  } catch (__error) {
    if (uniffiIsDebug && __error instanceof Error) {
      __error.stack = __stack;
    }
    throw __error;
  }
}
function bridgeVersion() {
  return ((__rb) => {
    try {
      return FfiConverterString.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCall(
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_bridge_version(
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function close(connectionId) {
  uniffiCaller.rustCallWithError(
    /*liftError:*/
    FfiConverterTypeIrohBridgeError.lift.bind(FfiConverterTypeIrohBridgeError),
    /*caller:*/
    (callStatus) => {
      iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_close(
        FfiConverterString.lower(connectionId, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  );
}
function connect(nodeId2, alpn, addressHint, timeoutMs) {
  return ((__rb) => {
    try {
      return FfiConverterString.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCallWithError(
    /*liftError:*/
    FfiConverterTypeIrohBridgeError.lift.bind(FfiConverterTypeIrohBridgeError),
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_connect(
        FfiConverterString.lower(nodeId2, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterString.lower(alpn, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterOptionalString.lower(addressHint, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterOptionalUInt32.lower(timeoutMs, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function connectTarget(targetKind, nodeId2, endpointTicket, directAddresses, relayUrl, alpn, timeoutMs) {
  return ((__rb) => {
    try {
      return FfiConverterString.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCallWithError(
    /*liftError:*/
    FfiConverterTypeIrohBridgeError.lift.bind(FfiConverterTypeIrohBridgeError),
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_connect_target(
        FfiConverterString.lower(targetKind, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterOptionalString.lower(nodeId2, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterOptionalString.lower(endpointTicket, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterOptionalSequenceString.lower(directAddresses, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterOptionalString.lower(relayUrl, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterString.lower(alpn, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterOptionalUInt32.lower(timeoutMs, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
async function dialDiagnostics(relayUrl, timeoutMs, asyncOpts_) {
  const __stack = uniffiIsDebug ? new Error().stack : void 0;
  try {
    return await (0, import_core.uniffiRustCallAsync)(
      /*rustCaller:*/
      uniffiCaller,
      /*rustFutureFunc:*/
      () => {
        return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_dial_diagnostics(
          FfiConverterOptionalString.lower(relayUrl, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
          FfiConverterOptionalUInt32.lower(timeoutMs, iroh_mobile_bridge_ffi_default().rustbuffer_alloc)
        );
      },
      /*pollFunc:*/
      iroh_mobile_bridge_ffi_default().ubrn_ffi_iroh_mobile_bridge_rust_future_poll_rust_buffer,
      /*cancelFunc:*/
      iroh_mobile_bridge_ffi_default().ubrn_ffi_iroh_mobile_bridge_rust_future_cancel_rust_buffer,
      /*completeFunc:*/
      iroh_mobile_bridge_ffi_default().ubrn_ffi_iroh_mobile_bridge_rust_future_complete_rust_buffer,
      /*freeFunc:*/
      iroh_mobile_bridge_ffi_default().ubrn_ffi_iroh_mobile_bridge_rust_future_free_rust_buffer,
      // Async returns always go through the JS-side converter: the
      // FFI symbol returns the future handle (u64), and the user-level
      // RustBuffer comes back via the shared `rust_future_complete_*`
      // export. The bytes the runtime hands back must be deserialized
      // here using the per-callable return-type converter.
      /*liftFunc:*/
      FfiConverterString.lift.bind(FfiConverterString),
      /*liftString:*/
      FfiConverterString.lift.bind(FfiConverterString),
      /*asyncOpts:*/
      asyncOpts_
    );
  } catch (__error) {
    if (uniffiIsDebug && __error instanceof Error) {
      __error.stack = __stack;
    }
    throw __error;
  }
}
function echoRoundtrip(input) {
  return ((__rb) => {
    try {
      return FfiConverterString.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCall(
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_echo_roundtrip(
        FfiConverterString.lower(input, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function isRunning() {
  return import_core.FfiConverterBool.lift(uniffiCaller.rustCall(
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_is_running(
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function isStreamOpen(connectionId) {
  return import_core.FfiConverterBool.lift(uniffiCaller.rustCall(
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_is_stream_open(
        FfiConverterString.lower(connectionId, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function nextMessage(connectionId, timeoutMs) {
  return ((__rb) => {
    try {
      return FfiConverterOptionalBytes.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCallWithError(
    /*liftError:*/
    FfiConverterTypeIrohBridgeError.lift.bind(FfiConverterTypeIrohBridgeError),
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_next_message(
        FfiConverterString.lower(connectionId, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        import_core.FfiConverterUInt64.lower(timeoutMs, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function nodeId() {
  return ((__rb) => {
    try {
      return FfiConverterString.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCall(
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_node_id(
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function nodeIdHex() {
  return ((__rb) => {
    try {
      return FfiConverterString.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCall(
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_node_id_hex(
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function peerPath(nodeId2, alpn) {
  return ((__rb) => {
    try {
      return FfiConverterString.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCall(
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_peer_path(
        FfiConverterString.lower(nodeId2, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        FfiConverterString.lower(alpn, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function send(connectionId, data) {
  uniffiCaller.rustCallWithError(
    /*liftError:*/
    FfiConverterTypeIrohBridgeError.lift.bind(FfiConverterTypeIrohBridgeError),
    /*caller:*/
    (callStatus) => {
      iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_send(
        FfiConverterString.lower(connectionId, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        import_core.FfiConverterArrayBuffer.lower(data, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  );
}
function start(alpns) {
  uniffiCaller.rustCallWithError(
    /*liftError:*/
    FfiConverterTypeIrohBridgeError.lift.bind(FfiConverterTypeIrohBridgeError),
    /*caller:*/
    (callStatus) => {
      iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_start(
        FfiConverterOptionalSequenceString.lower(alpns, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  );
}
function startTcpForwarder(options) {
  return ((__rb) => {
    try {
      return FfiConverterTypeTcpForwarderInfo.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCallWithError(
    /*liftError:*/
    FfiConverterTypeIrohBridgeError.lift.bind(FfiConverterTypeIrohBridgeError),
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_start_tcp_forwarder(
        FfiConverterTypeTcpForwarderOptions.lower(options, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
function startWithOptions(options) {
  uniffiCaller.rustCallWithError(
    /*liftError:*/
    FfiConverterTypeIrohBridgeError.lift.bind(FfiConverterTypeIrohBridgeError),
    /*caller:*/
    (callStatus) => {
      iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_start_with_options(
        FfiConverterTypeEndpointStartOptions.lower(options, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  );
}
function stop() {
  uniffiCaller.rustCall(
    /*caller:*/
    (callStatus) => {
      iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_stop(
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  );
}
function stopTcpForwarder(id) {
  uniffiCaller.rustCall(
    /*caller:*/
    (callStatus) => {
      iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_stop_tcp_forwarder(
        FfiConverterString.lower(id, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  );
}
function tcpForwarderStats(id) {
  return ((__rb) => {
    try {
      return FfiConverterTypeTcpForwarderStats.lift(__rb);
    } finally {
      iroh_mobile_bridge_ffi_default().rustbuffer_free(__rb);
    }
  })(uniffiCaller.rustCallWithError(
    /*liftError:*/
    FfiConverterTypeIrohBridgeError.lift.bind(FfiConverterTypeIrohBridgeError),
    /*caller:*/
    (callStatus) => {
      return iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_fn_func_tcp_forwarder_stats(
        FfiConverterString.lower(id, iroh_mobile_bridge_ffi_default().rustbuffer_alloc),
        callStatus
      );
    },
    /*liftString:*/
    FfiConverterString.lift.bind(FfiConverterString)
  ));
}
var stringConverter = (() => {
  const encoder = new TextEncoder();
  const decoder = typeof TextDecoder !== "undefined" ? new TextDecoder() : {
    decode: (bytes) => iroh_mobile_bridge_ffi_default().ubrn_uniffi_internal_fn_func_ffi__string_from_buffer(
      bytes,
      void 0
    )
  };
  return {
    // Single-string lower() uses the C++ helper — TextEncoder.encode
    // measured ~43% slower on takeString benchmarks.
    stringToBytes: (s) => iroh_mobile_bridge_ffi_default().ubrn_uniffi_internal_fn_func_ffi__string_to_buffer(s, void 0),
    bytesToString: (ab) => decoder.decode(ab),
    // Direct C++ call — bypasses uniffiCaller.rustCall() overhead.
    // Matters for N-element arrays.
    stringByteLength: (s) => iroh_mobile_bridge_ffi_default().ubrn_uniffi_internal_fn_func_ffi__string_to_byte_length(s, void 0),
    // Encode directly into the RustBuffer backing store via
    // TextEncoder.encodeInto — zero intermediate allocation. Replaces
    // the old C++ write_string_into_buffer helper.
    writeStringIntoBuffer: (s, buf, offset) => {
      const view = new Uint8Array(
        buf.arrayBuffer,
        offset,
        buf.arrayBuffer.byteLength - offset
      );
      return encoder.encodeInto(s, view).written;
    },
    // Dedicated C++ helper — avoids per-read Uint8Array allocation and
    // the double property-lookup in string_from_buffer.
    readStringFromBuffer: (buf, offset, length) => iroh_mobile_bridge_ffi_default().ubrn_uniffi_internal_fn_func_ffi__read_string_from_buffer(buf, offset, length)
  };
})();
var FfiConverterString = (0, import_core.uniffiCreateFfiConverterString)(stringConverter);
var EndpointStartOptions = (() => {
  const defaults = () => ({});
  const create = (() => {
    return (0, import_core.uniffiCreateRecord)(defaults);
  })();
  return Object.freeze({
    create,
    new: create,
    defaults: () => Object.freeze(defaults())
  });
})();
var FfiConverterTypeEndpointStartOptions = (() => {
  class FFIConverter extends import_core.AbstractFfiConverterByteArray {
    read(from) {
      return {
        alpns: FfiConverterOptionalSequenceString.read(from),
        relayUrls: FfiConverterOptionalSequenceString.read(from),
        secretKey: FfiConverterOptionalString.read(from)
      };
    }
    write(value, into) {
      FfiConverterOptionalSequenceString.write(value.alpns, into);
      FfiConverterOptionalSequenceString.write(value.relayUrls, into);
      FfiConverterOptionalString.write(value.secretKey, into);
    }
    allocationSize(value) {
      return FfiConverterOptionalSequenceString.allocationSize(value.alpns) + FfiConverterOptionalSequenceString.allocationSize(value.relayUrls) + FfiConverterOptionalString.allocationSize(value.secretKey);
    }
  }
  ;
  return new FFIConverter();
})();
var TcpForwarderInfo = (() => {
  const defaults = () => ({});
  const create = (() => {
    return (0, import_core.uniffiCreateRecord)(defaults);
  })();
  return Object.freeze({
    create,
    new: create,
    defaults: () => Object.freeze(defaults())
  });
})();
var FfiConverterTypeTcpForwarderInfo = (() => {
  class FFIConverter extends import_core.AbstractFfiConverterByteArray {
    read(from) {
      return {
        id: FfiConverterString.read(from),
        port: import_core.FfiConverterUInt16.read(from)
      };
    }
    write(value, into) {
      FfiConverterString.write(value.id, into);
      import_core.FfiConverterUInt16.write(value.port, into);
    }
    allocationSize(value) {
      return FfiConverterString.allocationSize(value.id) + import_core.FfiConverterUInt16.allocationSize(value.port);
    }
  }
  ;
  return new FFIConverter();
})();
var TcpForwarderOptions = (() => {
  const defaults = () => ({});
  const create = (() => {
    return (0, import_core.uniffiCreateRecord)(defaults);
  })();
  return Object.freeze({
    create,
    new: create,
    defaults: () => Object.freeze(defaults())
  });
})();
var FfiConverterTypeTcpForwarderOptions = (() => {
  class FFIConverter extends import_core.AbstractFfiConverterByteArray {
    read(from) {
      return {
        nodeId: FfiConverterOptionalString.read(from),
        alpn: FfiConverterString.read(from),
        addressHint: FfiConverterOptionalString.read(from),
        targetKind: FfiConverterOptionalString.read(from),
        endpointTicket: FfiConverterOptionalString.read(from),
        directAddresses: FfiConverterOptionalSequenceString.read(from),
        relayUrl: FfiConverterOptionalString.read(from),
        listenPort: import_core.FfiConverterUInt16.read(from),
        preamble: FfiConverterOptionalBytes.read(from),
        timeoutMs: FfiConverterOptionalUInt32.read(from)
      };
    }
    write(value, into) {
      FfiConverterOptionalString.write(value.nodeId, into);
      FfiConverterString.write(value.alpn, into);
      FfiConverterOptionalString.write(value.addressHint, into);
      FfiConverterOptionalString.write(value.targetKind, into);
      FfiConverterOptionalString.write(value.endpointTicket, into);
      FfiConverterOptionalSequenceString.write(value.directAddresses, into);
      FfiConverterOptionalString.write(value.relayUrl, into);
      import_core.FfiConverterUInt16.write(value.listenPort, into);
      FfiConverterOptionalBytes.write(value.preamble, into);
      FfiConverterOptionalUInt32.write(value.timeoutMs, into);
    }
    allocationSize(value) {
      return FfiConverterOptionalString.allocationSize(value.nodeId) + FfiConverterString.allocationSize(value.alpn) + FfiConverterOptionalString.allocationSize(value.addressHint) + FfiConverterOptionalString.allocationSize(value.targetKind) + FfiConverterOptionalString.allocationSize(value.endpointTicket) + FfiConverterOptionalSequenceString.allocationSize(value.directAddresses) + FfiConverterOptionalString.allocationSize(value.relayUrl) + import_core.FfiConverterUInt16.allocationSize(value.listenPort) + FfiConverterOptionalBytes.allocationSize(value.preamble) + FfiConverterOptionalUInt32.allocationSize(value.timeoutMs);
    }
  }
  ;
  return new FFIConverter();
})();
var TcpForwarderStats = (() => {
  const defaults = () => ({});
  const create = (() => {
    return (0, import_core.uniffiCreateRecord)(defaults);
  })();
  return Object.freeze({
    create,
    new: create,
    defaults: () => Object.freeze(defaults())
  });
})();
var FfiConverterTypeTcpForwarderStats = (() => {
  class FFIConverter extends import_core.AbstractFfiConverterByteArray {
    read(from) {
      return {
        activeConnections: import_core.FfiConverterUInt32.read(from),
        totalConnections: import_core.FfiConverterUInt64.read(from),
        failedStreams: import_core.FfiConverterUInt64.read(from),
        bytesUp: import_core.FfiConverterUInt64.read(from),
        bytesDown: import_core.FfiConverterUInt64.read(from),
        activeDownMs: import_core.FfiConverterUInt64.read(from)
      };
    }
    write(value, into) {
      import_core.FfiConverterUInt32.write(value.activeConnections, into);
      import_core.FfiConverterUInt64.write(value.totalConnections, into);
      import_core.FfiConverterUInt64.write(value.failedStreams, into);
      import_core.FfiConverterUInt64.write(value.bytesUp, into);
      import_core.FfiConverterUInt64.write(value.bytesDown, into);
      import_core.FfiConverterUInt64.write(value.activeDownMs, into);
    }
    allocationSize(value) {
      return import_core.FfiConverterUInt32.allocationSize(value.activeConnections) + import_core.FfiConverterUInt64.allocationSize(value.totalConnections) + import_core.FfiConverterUInt64.allocationSize(value.failedStreams) + import_core.FfiConverterUInt64.allocationSize(value.bytesUp) + import_core.FfiConverterUInt64.allocationSize(value.bytesDown) + import_core.FfiConverterUInt64.allocationSize(value.activeDownMs);
    }
  }
  ;
  return new FFIConverter();
})();
var IrohBridgeError_Tags = /* @__PURE__ */ ((IrohBridgeError_Tags2) => {
  IrohBridgeError_Tags2["AlreadyStarted"] = "AlreadyStarted";
  IrohBridgeError_Tags2["NotStarted"] = "NotStarted";
  IrohBridgeError_Tags2["NotConnected"] = "NotConnected";
  IrohBridgeError_Tags2["InvalidNodeId"] = "InvalidNodeId";
  IrohBridgeError_Tags2["InvalidAddress"] = "InvalidAddress";
  IrohBridgeError_Tags2["InvalidTicket"] = "InvalidTicket";
  IrohBridgeError_Tags2["InvalidDialTarget"] = "InvalidDialTarget";
  IrohBridgeError_Tags2["InvalidFrame"] = "InvalidFrame";
  IrohBridgeError_Tags2["OperationFailed"] = "OperationFailed";
  IrohBridgeError_Tags2["InternalError"] = "InternalError";
  return IrohBridgeError_Tags2;
})(IrohBridgeError_Tags || {});
var IrohBridgeError = (() => {
  class AlreadyStarted_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "AlreadyStarted" /* AlreadyStarted */;
    constructor() {
      super("IrohBridgeError", "AlreadyStarted");
    }
    static new() {
      return new AlreadyStarted_();
    }
    static instanceOf(obj) {
      return obj.tag === "AlreadyStarted" /* AlreadyStarted */;
    }
    static hasInner(obj) {
      return false;
    }
  }
  class NotStarted_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "NotStarted" /* NotStarted */;
    constructor() {
      super("IrohBridgeError", "NotStarted");
    }
    static new() {
      return new NotStarted_();
    }
    static instanceOf(obj) {
      return obj.tag === "NotStarted" /* NotStarted */;
    }
    static hasInner(obj) {
      return false;
    }
  }
  class NotConnected_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "NotConnected" /* NotConnected */;
    constructor() {
      super("IrohBridgeError", "NotConnected");
    }
    static new() {
      return new NotConnected_();
    }
    static instanceOf(obj) {
      return obj.tag === "NotConnected" /* NotConnected */;
    }
    static hasInner(obj) {
      return false;
    }
  }
  class InvalidNodeId_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "InvalidNodeId" /* InvalidNodeId */;
    constructor() {
      super("IrohBridgeError", "InvalidNodeId");
    }
    static new() {
      return new InvalidNodeId_();
    }
    static instanceOf(obj) {
      return obj.tag === "InvalidNodeId" /* InvalidNodeId */;
    }
    static hasInner(obj) {
      return false;
    }
  }
  class InvalidAddress_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "InvalidAddress" /* InvalidAddress */;
    inner;
    constructor(inner) {
      super("IrohBridgeError", "InvalidAddress");
      this.inner = Object.freeze(inner);
    }
    static new(inner) {
      return new InvalidAddress_(inner);
    }
    static instanceOf(obj) {
      return obj.tag === "InvalidAddress" /* InvalidAddress */;
    }
    static hasInner(obj) {
      return InvalidAddress_.instanceOf(obj);
    }
    static getInner(obj) {
      return obj.inner;
    }
  }
  class InvalidTicket_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "InvalidTicket" /* InvalidTicket */;
    inner;
    constructor(inner) {
      super("IrohBridgeError", "InvalidTicket");
      this.inner = Object.freeze(inner);
    }
    static new(inner) {
      return new InvalidTicket_(inner);
    }
    static instanceOf(obj) {
      return obj.tag === "InvalidTicket" /* InvalidTicket */;
    }
    static hasInner(obj) {
      return InvalidTicket_.instanceOf(obj);
    }
    static getInner(obj) {
      return obj.inner;
    }
  }
  class InvalidDialTarget_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "InvalidDialTarget" /* InvalidDialTarget */;
    inner;
    constructor(inner) {
      super("IrohBridgeError", "InvalidDialTarget");
      this.inner = Object.freeze(inner);
    }
    static new(inner) {
      return new InvalidDialTarget_(inner);
    }
    static instanceOf(obj) {
      return obj.tag === "InvalidDialTarget" /* InvalidDialTarget */;
    }
    static hasInner(obj) {
      return InvalidDialTarget_.instanceOf(obj);
    }
    static getInner(obj) {
      return obj.inner;
    }
  }
  class InvalidFrame_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "InvalidFrame" /* InvalidFrame */;
    constructor() {
      super("IrohBridgeError", "InvalidFrame");
    }
    static new() {
      return new InvalidFrame_();
    }
    static instanceOf(obj) {
      return obj.tag === "InvalidFrame" /* InvalidFrame */;
    }
    static hasInner(obj) {
      return false;
    }
  }
  class OperationFailed_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "OperationFailed" /* OperationFailed */;
    inner;
    constructor(inner) {
      super("IrohBridgeError", "OperationFailed");
      this.inner = Object.freeze(inner);
    }
    static new(inner) {
      return new OperationFailed_(inner);
    }
    static instanceOf(obj) {
      return obj.tag === "OperationFailed" /* OperationFailed */;
    }
    static hasInner(obj) {
      return OperationFailed_.instanceOf(obj);
    }
    static getInner(obj) {
      return obj.inner;
    }
  }
  class InternalError_ extends import_core.UniffiError {
    /**
     * @private
     * This field is private and should not be used, use `tag` instead.
     */
    [import_core.uniffiTypeNameSymbol] = "IrohBridgeError";
    tag = "InternalError" /* InternalError */;
    constructor() {
      super("IrohBridgeError", "InternalError");
    }
    static new() {
      return new InternalError_();
    }
    static instanceOf(obj) {
      return obj.tag === "InternalError" /* InternalError */;
    }
    static hasInner(obj) {
      return false;
    }
  }
  function instanceOf(obj) {
    return obj[import_core.uniffiTypeNameSymbol] === "IrohBridgeError";
  }
  return Object.freeze({
    instanceOf,
    AlreadyStarted: AlreadyStarted_,
    NotStarted: NotStarted_,
    NotConnected: NotConnected_,
    InvalidNodeId: InvalidNodeId_,
    InvalidAddress: InvalidAddress_,
    InvalidTicket: InvalidTicket_,
    InvalidDialTarget: InvalidDialTarget_,
    InvalidFrame: InvalidFrame_,
    OperationFailed: OperationFailed_,
    InternalError: InternalError_
  });
})();
var FfiConverterTypeIrohBridgeError = (() => {
  const ordinalConverter = import_core.FfiConverterInt32;
  class FFIConverter extends import_core.AbstractFfiConverterByteArray {
    read(from) {
      switch (ordinalConverter.read(from)) {
        case 1:
          return new IrohBridgeError.AlreadyStarted();
        case 2:
          return new IrohBridgeError.NotStarted();
        case 3:
          return new IrohBridgeError.NotConnected();
        case 4:
          return new IrohBridgeError.InvalidNodeId();
        case 5:
          return new IrohBridgeError.InvalidAddress({ message: FfiConverterString.read(from) });
        case 6:
          return new IrohBridgeError.InvalidTicket({ message: FfiConverterString.read(from) });
        case 7:
          return new IrohBridgeError.InvalidDialTarget({ message: FfiConverterString.read(from) });
        case 8:
          return new IrohBridgeError.InvalidFrame();
        case 9:
          return new IrohBridgeError.OperationFailed({ message: FfiConverterString.read(from) });
        case 10:
          return new IrohBridgeError.InternalError();
        default:
          throw new import_core.UniffiInternalError.UnexpectedEnumCase();
      }
    }
    write(value, into) {
      switch (value.tag) {
        case "AlreadyStarted" /* AlreadyStarted */: {
          ordinalConverter.write(1, into);
          return;
        }
        case "NotStarted" /* NotStarted */: {
          ordinalConverter.write(2, into);
          return;
        }
        case "NotConnected" /* NotConnected */: {
          ordinalConverter.write(3, into);
          return;
        }
        case "InvalidNodeId" /* InvalidNodeId */: {
          ordinalConverter.write(4, into);
          return;
        }
        case "InvalidAddress" /* InvalidAddress */: {
          ordinalConverter.write(5, into);
          const inner = value.inner;
          FfiConverterString.write(inner.message, into);
          return;
        }
        case "InvalidTicket" /* InvalidTicket */: {
          ordinalConverter.write(6, into);
          const inner = value.inner;
          FfiConverterString.write(inner.message, into);
          return;
        }
        case "InvalidDialTarget" /* InvalidDialTarget */: {
          ordinalConverter.write(7, into);
          const inner = value.inner;
          FfiConverterString.write(inner.message, into);
          return;
        }
        case "InvalidFrame" /* InvalidFrame */: {
          ordinalConverter.write(8, into);
          return;
        }
        case "OperationFailed" /* OperationFailed */: {
          ordinalConverter.write(9, into);
          const inner = value.inner;
          FfiConverterString.write(inner.message, into);
          return;
        }
        case "InternalError" /* InternalError */: {
          ordinalConverter.write(10, into);
          return;
        }
        default:
          throw new import_core.UniffiInternalError.UnexpectedEnumCase();
      }
    }
    allocationSize(value) {
      switch (value.tag) {
        case "AlreadyStarted" /* AlreadyStarted */: {
          return ordinalConverter.allocationSize(1);
        }
        case "NotStarted" /* NotStarted */: {
          return ordinalConverter.allocationSize(2);
        }
        case "NotConnected" /* NotConnected */: {
          return ordinalConverter.allocationSize(3);
        }
        case "InvalidNodeId" /* InvalidNodeId */: {
          return ordinalConverter.allocationSize(4);
        }
        case "InvalidAddress" /* InvalidAddress */: {
          const inner = value.inner;
          let size = ordinalConverter.allocationSize(5);
          size += FfiConverterString.allocationSize(inner.message);
          return size;
        }
        case "InvalidTicket" /* InvalidTicket */: {
          const inner = value.inner;
          let size = ordinalConverter.allocationSize(6);
          size += FfiConverterString.allocationSize(inner.message);
          return size;
        }
        case "InvalidDialTarget" /* InvalidDialTarget */: {
          const inner = value.inner;
          let size = ordinalConverter.allocationSize(7);
          size += FfiConverterString.allocationSize(inner.message);
          return size;
        }
        case "InvalidFrame" /* InvalidFrame */: {
          return ordinalConverter.allocationSize(8);
        }
        case "OperationFailed" /* OperationFailed */: {
          const inner = value.inner;
          let size = ordinalConverter.allocationSize(9);
          size += FfiConverterString.allocationSize(inner.message);
          return size;
        }
        case "InternalError" /* InternalError */: {
          return ordinalConverter.allocationSize(10);
        }
        default:
          throw new import_core.UniffiInternalError.UnexpectedEnumCase();
      }
    }
  }
  return new FFIConverter();
})();
var FfiConverterSequenceString = new import_core.FfiConverterArray(FfiConverterString);
var FfiConverterOptionalSequenceString = new import_core.FfiConverterOptional(FfiConverterSequenceString);
var FfiConverterOptionalString = new import_core.FfiConverterOptional(FfiConverterString);
var FfiConverterOptionalBytes = new import_core.FfiConverterOptional(import_core.FfiConverterArrayBuffer);
var FfiConverterOptionalUInt32 = new import_core.FfiConverterOptional(import_core.FfiConverterUInt32);
function uniffiEnsureInitialized() {
  const bindingsContractVersion = 30;
  const scaffoldingContractVersion = iroh_mobile_bridge_ffi_default().ubrn_ffi_iroh_mobile_bridge_uniffi_contract_version();
  if (bindingsContractVersion !== scaffoldingContractVersion) {
    throw new import_core.UniffiInternalError.ContractVersionMismatch(scaffoldingContractVersion, bindingsContractVersion);
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_accept_observed_address() !== 62509) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_accept_observed_address");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_bridge_version() !== 53151) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_bridge_version");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_close() !== 50746) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_close");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_connect() !== 61054) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_connect");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_connect_target() !== 43714) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_connect_target");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_dial_diagnostics() !== 2936) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_dial_diagnostics");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_echo_roundtrip() !== 22986) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_echo_roundtrip");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_is_running() !== 59482) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_is_running");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_is_stream_open() !== 2771) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_is_stream_open");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_next_message() !== 56656) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_next_message");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_node_id() !== 22079) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_node_id");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_node_id_hex() !== 48102) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_node_id_hex");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_peer_path() !== 12832) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_peer_path");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_send() !== 17431) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_send");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_start() !== 42673) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_start");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_start_tcp_forwarder() !== 37349) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_start_tcp_forwarder");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_start_with_options() !== 38266) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_start_with_options");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_stop() !== 53683) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_stop");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_stop_tcp_forwarder() !== 36656) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_stop_tcp_forwarder");
  }
  if (iroh_mobile_bridge_ffi_default().ubrn_uniffi_iroh_mobile_bridge_checksum_func_tcp_forwarder_stats() !== 58865) {
    throw new import_core.UniffiInternalError.ApiChecksumMismatch("uniffi_iroh_mobile_bridge_checksum_func_tcp_forwarder_stats");
  }
}
var iroh_mobile_bridge_default = Object.freeze({
  initialize: uniffiEnsureInitialized,
  converters: {
    FfiConverterTypeEndpointStartOptions,
    FfiConverterTypeIrohBridgeError,
    FfiConverterTypeTcpForwarderInfo,
    FfiConverterTypeTcpForwarderOptions,
    FfiConverterTypeTcpForwarderStats
  }
});
// Annotate the CommonJS export names for ESM import in node:
0 && (module.exports = {
  EndpointStartOptions,
  IrohBridgeError,
  IrohBridgeError_Tags,
  TcpForwarderInfo,
  TcpForwarderOptions,
  TcpForwarderStats,
  acceptObservedAddress,
  bridgeVersion,
  close,
  connect,
  connectTarget,
  dialDiagnostics,
  echoRoundtrip,
  isRunning,
  isStreamOpen,
  nextMessage,
  nodeId,
  nodeIdHex,
  peerPath,
  send,
  start,
  startTcpForwarder,
  startWithOptions,
  stop,
  stopTcpForwarder,
  tcpForwarderStats
});
