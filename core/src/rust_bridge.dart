//...dart

import 'dart:ffi';
import 'dart:convert';
import 'package:ffi/ffi.dart';

class RustBridge {
  static final DynamicLibrary _lib = Platform.isAndroid
      ? DynamicLibrary.open('libopendpn_core.so')
      : DynamicLibrary.process();

  final _startSocks5 = _lib.lookupFunction<Pointer<Utf8> Function(Uint16), Pointer<Utf8> Function(int)>('start_socks5');
  final _startTor = _lib.lookupFunction<Pointer<Utf8> Function(Pointer<Utf8>), Pointer<Utf8> Function(Pointer<Utf8>)>('start_tor');
  // ... остальные функции

  String startSocks5(int port) {
    final ptr = _startSocks5(port);
    return _readString(ptr);
  }

  String startTor(Map<String, dynamic> config) {
    final jsonStr = jsonEncode(config);
    final ptr = jsonStr.toNativeUtf8();
    final resultPtr = _startTor(ptr);
    return _readString(resultPtr);
  }

  String _readString(Pointer<Utf8> ptr) {
    final str = ptr.toDartString();
    malloc.free(ptr);
    return str;
  }
}
String getServerList() => _readString(_getServerList());
String pingServer(String url) {
  final urlPtr = url.toNativeUtf8();
  final resultPtr = _pingServer(urlPtr);
  malloc.free(urlPtr);
  return _readString(resultPtr);
}

final _getServerList = _lib.lookupFunction<
Pointer<Utf8> Function(),
Pointer<Utf8> Function()>('get_server_list_from_current');

String getServerList() => _readString(_getServerList());
