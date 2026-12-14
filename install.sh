#!/bin/sh
set -eu

echo "Compilando termi-os (release)..."
cargo build --release

mkdir -p "$HOME/.local/bin"
rm -f "$HOME/.local/bin/termi-os"
cp target/release/termi-os "$HOME/.local/bin/termi-os"
chmod +x "$HOME/.local/bin/termi-os"

echo ""
echo "Instalado en $HOME/.local/bin/termi-os"
echo "Asegúrate de tener \$HOME/.local/bin en tu PATH."
echo "Ejecuta 'termi-os --demo' para probar el lanzador con datos de ejemplo."
