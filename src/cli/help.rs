pub const HELP: &str = "\
SpaceHound — sniff out lost disk space.

USAGE:
    spacehound [PATH]                 Open the GUI, optionally at PATH
    spacehound [--shot <FILE>] [--views <N>] [PATH]
    spacehound-cli scan <PATH> [OPTIONS]  Scan without a window and print a report
    spacehound-cli --help | --version

GUI OPTIONS:
    --shot <FILE>        Render one frame, save it as PNG and exit
    --views <N>          Open with N treemap views (1, 2 or 4; default 1)

SCAN OPTIONS (spacehound-cli):
    --json <FILE>        Write a JSON report of the whole tree
    --csv <FILE>         Write a CSV of files, largest first
    --html <FILE>        Write a self-contained HTML treemap report
    --snapshot <FILE>    Save a snapshot for instant reopening in the GUI
    --top <N>            Entries shown in the terminal report (default 20)
    --min-size <SIZE>    Ignore entries smaller than SIZE (e.g. 1mb, 500kb)
    --depth <N>          Limit the JSON tree depth (default: unlimited)
    --csv-limit <N>      Only export the N largest files to CSV
    --threads <N>        Scanner threads (default: logical CPU count)
    --one-file-system    Do not cross filesystem boundaries (Unix)
    --skip-hidden        Skip dot-prefixed entries
    --streams            Count NTFS alternate data streams (Windows, slower)

EXAMPLES:
    spacehound ~/Downloads
    spacehound-cli scan /var/log --json report.json --top 30
    spacehound-cli scan C:\\ --csv files.csv --min-size 10mb
";
