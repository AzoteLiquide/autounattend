#!/usr/bin/env python3
"""Checks the format of the answer file against Microsoft's documentation.

Each official setting has its page, whose address is derived from its path in the file:
component, then tags, in lowercase and separated by hyphens. This script reads a file
produced by autounattend, derives the address of each of its tags and checks that the page
exists and that it cites the pass where the tag is stored.

A single run thus covers all the tags that the types in src/unattend know how to write.

Usage: python3 tests/documentation.py file.xml
"""

import sys
import time
import urllib.error
import urllib.request
import xml.etree.ElementTree as ET

BASE = "https://learn.microsoft.com/en-us/windows-hardware/customize/desktop/unattend/"
NAMESPACE = "{urn:schemas-microsoft-com:unattend}"

# The tags that no longer have a page of their own: the address of a Microsoft page that
# describes them, and the text that must be found there.
EXCEPTIONS = {
    # Compressed Windows: the page for the setting was removed, the one for the feature still names it.
    "microsoft-windows-setup-imageinstall-osimage-compact": (
        "https://learn.microsoft.com/en-us/windows-hardware/manufacture/desktop/compact-os",
        "OSImage\\Compact",
    ),
}


def paths(answer_file):
    """The tags of the file: (pass, address of the page)."""
    found = {}
    root = ET.parse(answer_file).getroot()
    for settings in root.findall(f"{NAMESPACE}settings"):
        for component in settings.findall(f"{NAMESPACE}component"):
            def walk(element, trail):
                for child in element:
                    name = child.tag.removeprefix(NAMESPACE)
                    slug = "-".join([trail, name]).lower()
                    found.setdefault(slug, settings.get("pass"))
                    walk(child, f"{trail}-{name}")
            walk(component, component.get("name"))
    return sorted(found.items())


def fetch(url):
    """The text of the page, or the error code."""
    request = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 (documentation check)"})
    for attempt in range(4):
        try:
            with urllib.request.urlopen(request, timeout=30) as response:
                return response.read().decode("utf-8", "replace"), response.status
        except urllib.error.HTTPError as error:
            if error.code in (429, 500, 502, 503) and attempt < 3:
                time.sleep(5 * (attempt + 1))
                continue
            return "", error.code
        except (urllib.error.URLError, TimeoutError):
            if attempt < 3:
                time.sleep(5 * (attempt + 1))
                continue
            return "", 0
    return "", 0


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    missing, unreachable, wrong_pass = [], [], []
    entries = paths(sys.argv[1])
    for slug, configuration_pass in entries:
        url, expected = EXCEPTIONS.get(slug, (BASE + slug, configuration_pass))
        text, status = fetch(url)
        if status == 404:
            missing.append(slug)
            print(f"  MISSING   {slug}")
        elif status != 200:
            unreachable.append(slug)
            print(f"  UNREACHED {slug} (code {status})")
        elif expected not in text:
            wrong_pass.append(f"{slug} : the page does not cite {expected}")
            print(f"  WRONG     {slug} : {expected} is not cited")
        else:
            print(f"  ok        {slug} ({configuration_pass})")
        time.sleep(0.3)

    print(f"\n{len(entries)} tags checked.")
    if unreachable:
        print(f"{len(unreachable)} page(s) could not be read: check incomplete, not a failure.")
    if missing or wrong_pass:
        print(f"{len(missing)} tag(s) without a page and {len(wrong_pass)} stored in a pass the page does not cite.")
        sys.exit(1)
    print("All tags read are documented by Microsoft, in their pass.")


if __name__ == "__main__":
    main()
