$ErrorActionPreference = 'Stop'

foreach ($name in @('paperprism', 'paperprism-mcp', 'paperprism-studio')) {
    Uninstall-BinFile -Name $name
}
