import 'dart:convert';
import 'package:flutter/material.dart';
import 'package:flutter_gen/gen_l10n/app_localizations.dart';
import '../services/rust_bridge.dart';

class ProtocolsScreen extends StatefulWidget {
  const ProtocolsScreen({super.key});

  @override
  State<ProtocolsScreen> createState() => _ProtocolsScreenState();
}

class _ProtocolsScreenState extends State<ProtocolsScreen> {
  final _torHost = TextEditingController(text: '127.0.0.1');
  final _torPort = TextEditingController(text: '9050');
  final _i2pHost = TextEditingController(text: '127.0.0.1');
  final _i2pPort = TextEditingController(text: '7656');
  final _mtHost = TextEditingController();
  final _mtPort = TextEditingController(text: '443');
  final _mtSecret = TextEditingController();
  final _p2pBootstrap = TextEditingController();

  bool _torConnected = false;
  bool _i2pConnected = false;
  bool _mtConnected = false;

  @override
  void initState() {
    super.initState();
    _checkStatuses();
  }

  void _checkStatuses() {
    setState(() {
      _torConnected = RustBridge.torStatus() == 1;
      _i2pConnected = RustBridge.i2pStatus() == 1;
      _mtConnected = RustBridge.mtprotoStatus() == 1;
    });
  }

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context)!;
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(title: Text(l10n.protocolsTitle)),
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          // ========== TOR ==========
          _buildSection(
            icon: Icons.security,
            title: l10n.torTitle,
            color: Colors.purple,
            child: Column(
              children: [
                Row(
                  children: [
                    Expanded(
                      child: TextField(
                        controller: _torHost,
                        decoration: InputDecoration(labelText: l10n.proxyHost, border: const OutlineInputBorder()),
                      ),
                    ),
                    const SizedBox(width: 8),
                    SizedBox(
                      width: 100,
                      child: TextField(
                        controller: _torPort,
                        decoration: InputDecoration(labelText: l10n.proxyPort, border: const OutlineInputBorder()),
                        keyboardType: TextInputType.number,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                SizedBox(
                  width: double.infinity,
                  child: FilledButton.icon(
                    onPressed: () {
                      final port = int.tryParse(_torPort.text) ?? 9050;
                      RustBridge.torConnect(_torHost.text, port);
                      Future.delayed(const Duration(seconds: 2), _checkStatuses);
                    },
                    icon: Icon(_torConnected ? Icons.refresh : Icons.power_settings_new),
                    label: Text(_torConnected ? l10n.disconnect : l10n.connect),
                  ),
                ),
              ],
            ),
          ),

          // ========== I2P ==========
          _buildSection(
            icon: Icons.vpn_lock,
            title: l10n.i2pTitle,
            color: Colors.indigo,
            child: Column(
              children: [
                Row(
                  children: [
                    Expanded(
                      child: TextField(
                        controller: _i2pHost,
                        decoration: InputDecoration(labelText: l10n.proxyHost, border: const OutlineInputBorder()),
                      ),
                    ),
                    const SizedBox(width: 8),
                    SizedBox(
                      width: 100,
                      child: TextField(
                        controller: _i2pPort,
                        decoration: InputDecoration(labelText: l10n.proxyPort, border: const OutlineInputBorder()),
                        keyboardType: TextInputType.number,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                SizedBox(
                  width: double.infinity,
                  child: FilledButton.icon(
                    onPressed: () {
                      final port = int.tryParse(_i2pPort.text) ?? 7656;
                      RustBridge.i2pConnect(_i2pHost.text, port);
                      Future.delayed(const Duration(seconds: 2), _checkStatuses);
                    },
                    icon: Icon(_i2pConnected ? Icons.refresh : Icons.power_settings_new),
                    label: Text(_i2pConnected ? l10n.disconnect : l10n.connect),
                  ),
                ),
              ],
            ),
          ),

          // ========== MTProto ==========
          _buildSection(
            icon: Icons.telegram,
            title: l10n.mtprotoTitle,
            color: Colors.blue,
            child: Column(
              children: [
                TextField(
                  controller: _mtHost,
                  decoration: InputDecoration(labelText: l10n.proxyHost, border: const OutlineInputBorder()),
                ),
                const SizedBox(height: 8),
                Row(
                  children: [
                    SizedBox(
                      width: 100,
                      child: TextField(
                        controller: _mtPort,
                        decoration: InputDecoration(labelText: l10n.proxyPort, border: const OutlineInputBorder()),
                        keyboardType: TextInputType.number,
                      ),
                    ),
                    const SizedBox(width: 8),
                    Expanded(
                      child: TextField(
                        controller: _mtSecret,
                        decoration: InputDecoration(labelText: l10n.proxySecret, border: const OutlineInputBorder()),
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 12),
                SizedBox(
                  width: double.infinity,
                  child: FilledButton.icon(
                    onPressed: () {
                      final port = int.tryParse(_mtPort.text) ?? 443;
                      RustBridge.mtprotoAdd(_mtHost.text, port, _mtSecret.text);
                      Future.delayed(const Duration(seconds: 2), _checkStatuses);
                    },
                    icon: const Icon(Icons.add),
                    label: Text(l10n.addProxy),
                  ),
                ),
              ],
            ),
          ),

          // ========== P2P ==========
          _buildSection(
            icon: Icons.hub,
            title: l10n.p2pTitle,
            color: Colors.teal,
            child: Column(
              children: [
                TextField(
                  controller: _p2pBootstrap,
                  decoration: InputDecoration(
                    labelText: l10n.bootstrapNode,
                    hintText: 'dht.opendpn.org:6881',
                    border: const OutlineInputBorder(),
                  ),
                ),
                const SizedBox(height: 12),
                SizedBox(
                  width: double.infinity,
                  child: FilledButton.icon(
                    onPressed: () {
                      if (_p2pBootstrap.text.isNotEmpty) {
                        RustBridge.p2pBootstrap(_p2pBootstrap.text);
                      }
                    },
                    icon: const Icon(Icons.add_link),
                    label: Text(l10n.addProxy),
                  ),
                ),
                const SizedBox(height: 8),
                FutureBuilder(
                  future: Future.delayed(const Duration(milliseconds: 500), () => RustBridge.p2pPeers()),
                  builder: (ctx, snap) {
                    if (!snap.hasData) return const SizedBox();
                    final peers = jsonDecode(snap.data!);
                    if (peers is! List || peers.isEmpty) return const SizedBox();
                    return Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text('${l10n.peers}:', style: theme.textTheme.bodySmall),
                        ...peers.map((p) => ListTile(
                          dense: true,
                          leading: const Icon(Icons.circle, size: 10, color: Colors.green),
                          title: Text(p['endpoint'] ?? '', style: const TextStyle(fontSize: 12)),
                          trailing: Text('${p['latency_ms']}ms', style: const TextStyle(fontSize: 11)),
                        )),
                      ],
                    );
                  },
                ),
              ],
            ),
          ),

          const SizedBox(height: 32),
        ],
      ),
    );
  }

  Widget _buildSection({
    required IconData icon,
    required String title,
    required Color color,
    required Widget child,
  }) {
    return Card(
      margin: const EdgeInsets.only(bottom: 16),
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Icon(icon, color: color),
                const SizedBox(width: 12),
                Text(title, style: Theme.of(context).textTheme.titleMedium?.copyWith(fontWeight: FontWeight.bold)),
              ],
            ),
            const Divider(height: 24),
            child,
          ],
        ),
      ),
    );
  }
}
