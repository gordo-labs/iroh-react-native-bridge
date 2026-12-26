export type IrohBridgeConnection = {
  send(data: Uint8Array | number[]): Promise<void>;
  onMessage(handler: (data: Uint8Array) => void): () => void;
  onClose(handler: () => void): () => void;
  onError(handler: (error: Error) => void): () => void;
  isClosed(): boolean;
  close(): Promise<void>;
};

export type IrohBridgeSession = {
  openStream(): Promise<IrohBridgeConnection>;
  isClosed(): boolean;
  close(): Promise<void>;
};

export type IrohStartOptions = {
  alpns?: string[];
  /**
   * Relay servers for this endpoint. Omit for the Iroh default relays, pass `[]`
   * to disable relays (direct addresses only), or pass up to 8 relay URLs to use
   * only those relays.
   */
  relayUrls?: string[];
  /**
   * 32-byte Ed25519 secret key (64 hex chars) for a stable endpoint id across
   * restarts. Store it in secure storage; omit for a fresh random identity.
   */
  secretKey?: string;
};

export type IrohConnectOptions = {
  nodeId: string;
  alpn: string;
  addressHint?: string | null;
  timeoutMs?: number;
};

export type IrohEndpointTicketTarget = {
  kind: "endpoint-ticket";
  /** Canonical `EndpointTicket` string produced by the official `iroh-tickets` crate. */
  ticket: string;
};

export type IrohEndpointAddressTarget = {
  kind: "endpoint-address";
  nodeId: string;
  directAddresses?: string[];
  relayUrl?: string | null;
};

export type IrohDialTarget = IrohEndpointTicketTarget | IrohEndpointAddressTarget;

export type IrohConnectTargetOptions = {
  target: IrohDialTarget;
  alpn: string;
  timeoutMs?: number;
};

export type IrohBridgeErrorCode =
  | "ALREADY_STARTED"
  | "NOT_STARTED"
  | "NOT_CONNECTED"
  | "INVALID_NODE_ID"
  | "INVALID_ADDRESS"
  | "INVALID_TICKET"
  | "INVALID_DIAL_TARGET"
  | "INVALID_FRAME"
  | "DIAL_TIMEOUT"
  | "STREAM_OPEN_TIMEOUT"
  | "BACKPRESSURE"
  | "OPERATION_FAILED"
  | "INTERNAL"
  | "UNSUPPORTED_NATIVE_API"
  | "UNKNOWN";

export declare class IrohBridgeError extends Error {
  readonly code: IrohBridgeErrorCode;
  readonly cause?: unknown;
}

export type IrohTcpForwarderOptions = (IrohConnectOptions | IrohConnectTargetOptions) & {
  /** Loopback port to listen on; 0 (default) picks a free one. */
  listenPort?: number;
  /** Bytes written at the start of every forwarded stream, before any TCP data. */
  preamble?: Uint8Array;
};

export type IrohTcpForwarderStats = {
  activeConnections: number;
  totalConnections: number;
  failedStreams: number;
  bytesUp: number;
  bytesDown: number;
  /** Milliseconds during which data was arriving; bytesDown * 8 / activeDownMs = kbit/s. */
  activeDownMs: number;
};

export type IrohTcpForwarder = {
  readonly id: string;
  /** Port on 127.0.0.1 that forwards each accepted TCP connection over its own QUIC stream. */
  readonly port: number;
  stats(): IrohTcpForwarderStats;
  stop(): Promise<void>;
  isStopped(): boolean;
};

export type IrohBridge = {
  bridgeVersion(): string | Promise<string>;
  nodeId(): string | Promise<string>;
  /** Running endpoint id as lowercase hex; empty when stopped or with older native artifacts. */
  nodeIdHex(): string | Promise<string>;
  start(options?: IrohStartOptions): Promise<void>;
  stop(): Promise<void>;
  isRunning(): boolean | Promise<boolean>;
  /**
   * Why a dial may be failing. Never rejects; `{ unavailable: true }` with a native runtime that predates it.
   * `relay.dns.error` = name resolution fails on this network; every `relay.tcp[].ok` false = the relay cannot be
   * reached from here; all fine = the relay cannot reach the peer.
   */
  dialDiagnostics(options?: { relayUrl?: string; timeoutMs?: number }): Promise<IrohDialDiagnostics>;
  /** A trusted direct peer reported this endpoint's public UDP socket. Expires in 30s. */
  acceptObservedAddress(options: { nodeId: string; alpn: string; address: string }): Promise<boolean>;
  /**
   * Network path of the cached session to `nodeId` for `alpn`. Snapshot only; never dials and never rejects.
   * `path`: `direct` (IP only), `relay` (relay only), `mixed` (both open), `none` (no live session).
   * `selected` is the path carrying data now. `{ unavailable: true }` with a native runtime that predates it.
   */
  peerPath(options: { nodeId: string; alpn: string }): IrohPeerPath;
  /** Opens one framed QUIC stream, reusing a warm peer session when possible. */
  connect(options: IrohConnectOptions): Promise<IrohBridgeConnection>;
  /** Opens a stream from a validated endpoint ticket or explicit endpoint address. */
  connectTarget(options: IrohConnectTargetOptions): Promise<IrohBridgeConnection>;
  /** Logical session helper for owning several independent QUIC streams. */
  openSession(options: IrohConnectOptions): Promise<IrohBridgeSession>;
  /** Logical session helper using the typed dial-target contract. */
  openTargetSession(options: IrohConnectTargetOptions): Promise<IrohBridgeSession>;
  /**
   * Listens on 127.0.0.1 and forwards every accepted TCP connection over its own
   * bidirectional QUIC stream on the shared peer session. Bytes never cross the JS bridge.
   */
  startTcpForwarder(options: IrohTcpForwarderOptions): Promise<IrohTcpForwarder>;
};

export declare const MODULE_NAME = "IrohBridge";
export declare function getIrohBridge(): IrohBridge;
export default getIrohBridge;

export type IrohDialDiagnostics = {
  unavailable?: boolean;
  error?: string;
  running?: boolean;
  nodeId?: string;
  homeRelayConnected?: boolean;
  homeRelayWaitMs?: number;
  homeRelays?: string[];
  localIpv4Addrs?: number;
  localIpv6Addrs?: number;
  cachedSessions?: number;
  openStreams?: number;
  relay?: {
    host?: string;
    url?: string;
    error?: string;
    dnsMs?: number;
    dns?: { ipv4?: number; ipv6?: number; error?: string };
    tcp?: Array<{ family: 'ipv4' | 'ipv6'; ok: boolean; ms: number; error: string | null }>;
  };
};

export type IrohPeerPath = {
  unavailable?: boolean;
  error?: string;
  /** `direct`: only IP paths open; `relay`: only relay paths; `mixed`: both open; `none`: no live session. */
  path?: 'direct' | 'relay' | 'mixed' | 'none';
  /** Kind of the path QUIC currently sends application data on. */
  selected?: 'direct' | 'relay' | null;
  /** Relay URL of the selected relay path (or of any open relay path). Null when none. */
  relayUrl?: string | null;
  /** Number of open network paths on the session. */
  openPaths?: number;
  /** Whether the selected IPv4 peer is in 100.64/10. Null for other transports. */
  selectedSharedV4?: boolean | null;
  /** Cumulative initiations across all peers since endpoint start. */
  endpointHolepunchAttempts?: number;
  /** Cached endpoint observations. No additional network probes are sent. */
  network?: {
    reportReady: boolean;
    observedV4: boolean | null;
    observedV6: boolean | null;
    udpV4: boolean | null;
    udpV6: boolean | null;
    mappingVariesV4: boolean | null;
  };
};
