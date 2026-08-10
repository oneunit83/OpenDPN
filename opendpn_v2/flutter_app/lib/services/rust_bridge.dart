import 'dart:ffi';
import 'dart:io';
import 'package:ffi/ffi.dart';

DynamicLibrary _openLib() {
  if (Platform.isAndroid) return DynamicLibrary.open('libopendpn_core.so');
  if (Platform.isIOS) return DynamicLibrary.process();
  if (Platform.isLinux) return DynamicLibrary.open('libopendpn_core.so');
  if (Platform.isMacOS) return DynamicLibrary.open('libopendpn_core.dylib');
  if (Platform.isWindows) return DynamicLibrary.open('opendpn_core.dll');
  throw UnsupportedError('Platform ${Platform.operatingSystem}');
}

final _lib = _openLib();

// Init
typedef _InitC = Int32 Function(Pointer<Utf8>);
typedef _InitDart = int Function(Pointer<Utf8>);

// Status
typedef _GetStatusC = Pointer<Utf8> Function();
typedef _GetStatusDart = Pointer<Utf8> Function();

// DNS
typedef _SetDNSC = Int32 Function(Int32);
typedef _SetDNSDart = int Function(int);
typedef _ResolveC = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _ResolveDart = Pointer<Utf8> Function(Pointer<Utf8>);

// SOCKS
typedef _StartSocksC = Int32 Function(Pointer<Utf8>, Uint16);
typedef _StartSocksDart = int Function(Pointer<Utf8>, int);

// Scanner
typedef _StartScanC = Int32 Function();
typedef _StartScanDart = int Function();
typedef _GetScanC = Pointer<Utf8> Function();
typedef _GetScanDart = Pointer<Utf8> Function();

// Tor
typedef _TorConnectC = Int32 Function(Pointer<Utf8>, Uint16);
typedef _TorConnectDart = int Function(Pointer<Utf8>, int);
typedef _TorStatusC = Int32 Function();
typedef _TorStatusDart = int Function();

// I2P
typedef _I2PConnectC = Int32 Function(Pointer<Utf8>, Uint16);
typedef _I2PConnectDart = int Function(Pointer<Utf8>, int);
typedef _I2PStatusC = Int32 Function();
typedef _I2PStatusDart = int Function();

// MTProto
typedef _MTAddC = Int32 Function(Pointer<Utf8>, Uint16, Pointer<Utf8>);
typedef _MTAddDart = int Function(Pointer<Utf8>, int, Pointer<Utf8>);
typedef _MTStatusC = Int32 Function();
typedef _MTStatusDart = int Function();

// P2P
typedef _P2PBootstrapC = Int32 Function(Pointer<Utf8>);
typedef _P2PBootstrapDart = int Function(Pointer<Utf8>);
typedef _P2PPeersC = Pointer<Utf8> Function();
typedef _P2PPeersDart = Pointer<Utf8> Function();

// Blockchain / Identity
typedef _GenIdC = Pointer<Utf8> Function();
typedef _GenIdDart = Pointer<Utf8> Function();
typedef _SignC = Pointer<Utf8> Function(Pointer<Utf8>);
typedef _SignDart = Pointer<Utf8> Function(Pointer<Utf8>);

// PQ Crypto
typedef _PQGenC = Pointer<Utf8> Function();
typedef _PQGenDart = Pointer<Utf8> Function();

// Free
typedef _FreeC = Void Function(Pointer<Utf8>);
typedef _FreeDart = void Function(Pointer<Utf8>);

class RustBridge {
  static final _init = _lib.lookupFunction<_InitC, _InitDart>('opendpn_init');
  static final _getStatus = _lib.lookupFunction<_GetStatusC, _GetStatusDart>('opendpn_get_status');
  static final _setDNS = _lib.lookupFunction<_SetDNSC, _SetDNSDart>('opendpn_set_dns_mode');
  static final _resolve = _lib.lookupFunction<_ResolveC, _ResolveDart>('opendpn_resolve_dns');
  static final _startSocks = _lib.lookupFunction<_StartSocksC, _StartSocksDart>('opendpn_start_socks');
  static final _startScan = _lib.lookupFunction<_StartScanC, _StartScanDart>('opendpn_start_scan');
  static final _getScan = _lib.lookupFunction<_GetScanC, _GetScanDart>('opendpn_get_scan_results');
  static final _torConnect = _lib.lookupFunction<_TorConnectC, _TorConnectDart>('opendpn_tor_connect');
  static final _torStatus = _lib.lookupFunction<_TorStatusC, _TorStatusDart>('opendpn_tor_get_status');
  static final _i2pConnect = _lib.lookupFunction<_I2PConnectC, _I2PConnectDart>('opendpn_i2p_connect');
  static final _i2pStatus = _lib.lookupFunction<_I2PStatusC, _I2PStatusDart>('opendpn_i2p_get_status');
  static final _mtAdd = _lib.lookupFunction<_MTAddC, _MTAddDart>('opendpn_mtproto_add_proxy');
  static final _mtStatus = _lib.lookupFunction<_MTStatusC, _MTStatusDart>('opendpn_mtproto_get_status');
  static final _p2pBootstrap = _lib.lookupFunction<_P2PBootstrapC, _P2PBootstrapDart>('opendpn_p2p_bootstrap');
  static final _p2pPeers = _lib.lookupFunction<_P2PPeersC, _P2PPeersDart>('opendpn_p2p_get_peers');
  static final _genId = _lib.lookupFunction<_GenIdC, _GenIdDart>('opendpn_generate_identity');
  static final _sign = _lib.lookupFunction<_SignC, _SignDart>('opendpn_sign_message');
  static final _pqGen = _lib.lookupFunction<_PQGenC, _PQGenDart>('opendpn_pq_generate_kem');
  static final _free = _lib.lookupFunction<_FreeC, _FreeDart>('opendpn_free_string');

  static String _callStr(Pointer<Utf8> ptr) {
    try { return ptr.toDartString(); } finally { _free(ptr); }
  }

  static int init(String cfg) {
    final p = cfg.toNativeUtf8();
    try { return _init(p); } finally { calloc.free(p); }
  }

  static String getStatus() => _callStr(_getStatus());
  static int setDNS(int mode) => _setDNS(mode);
  static String resolve(String host) {
    final p = host.toNativeUtf8();
    try { return _callStr(_resolve(p)); } finally { calloc.free(p); }
  }

  static int startSocks(String host, int port) {
    final p = host.toNativeUtf8();
    try { return _startSocks(p, port); } finally { calloc.free(p); }
  }

  static int startScan() => _startScan();
  static String getScanResults() => _callStr(_getScan());

  // Tor
  static int torConnect(String host, int port) {
    final p = host.toNativeUtf8();
    try { return _torConnect(p, port); } finally { calloc.free(p); }
  }
  static int torStatus() => _torStatus();

  // I2P
  static int i2pConnect(String host, int port) {
    final p = host.toNativeUtf8();
    try { return _i2pConnect(p, port); } finally { calloc.free(p); }
  }
  static int i2pStatus() => _i2pStatus();

  // MTProto
  static int mtprotoAdd(String host, int port, String secret) {
    final h = host.toNativeUtf8();
    final s = secret.toNativeUtf8();
    try { return _mtAdd(h, port, s); } finally { calloc.free(h); calloc.free(s); }
  }
  static int mtprotoStatus() => _mtStatus();

  // P2P
  static int p2pBootstrap(String addr) {
    final p = addr.toNativeUtf8();
    try { return _p2pBootstrap(p); } finally { calloc.free(p); }
  }
  static String p2pPeers() => _callStr(_p2pPeers());

  // Identity
  static String generateIdentity() => _callStr(_genId());
  static String signMessage(String msg) {
    final p = msg.toNativeUtf8();
    try { return _callStr(_sign(p)); } finally { calloc.free(p); }
  }

  // PQ
  static String pqGenerateKEM() => _callStr(_pqGen());
}
