import 'package:flutter/material.dart';

class ProtocolCard extends StatelessWidget {
  final String name;
  final String subtitle;
  final bool isActive;
  final String? latency;
  final String? info;
  final VoidCallback? onTap;
  final Widget? trailing;

  const ProtocolCard({
    super.key,
    required this.name,
    required this.subtitle,
    this.isActive = false,
    this.latency,
    this.info,
    this.onTap,
    this.trailing,
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Card(
      elevation: 1,
      margin: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(12),
        child: Padding(
          padding: const EdgeInsets.all(16),
          child: Row(
            children: [
              Container(
                width: 14,
                height: 14,
                decoration: BoxDecoration(
                  color: isActive ? Colors.green : Colors.red,
                  shape: BoxShape.circle,
                  boxShadow: [
                    BoxShadow(
                      color: (isActive ? Colors.green : Colors.red).withOpacity(0.4),
                      blurRadius: 8,
                      spreadRadius: 2,
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 16),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(name, style: theme.textTheme.titleMedium?.copyWith(fontWeight: FontWeight.bold)),
                    const SizedBox(height: 2),
                    Text(subtitle, style: theme.textTheme.bodySmall?.copyWith(color: theme.colorScheme.onSurfaceVariant)),
                    if (info != null) ...[
                      const SizedBox(height: 4),
                      Text(info!, style: theme.textTheme.bodySmall?.copyWith(fontSize: 11)),
                    ],
                  ],
                ),
              ),
              if (latency != null)
                Chip(
                  label: Text('${latency}ms', style: const TextStyle(fontSize: 12)),
                  backgroundColor: theme.colorScheme.primaryContainer,
                  padding: EdgeInsets.zero,
                  visualDensity: VisualDensity.compact,
                ),
              if (trailing != null) trailing!,
            ],
          ),
        ),
      ),
    );
  }
}
