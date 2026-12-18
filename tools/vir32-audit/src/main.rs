use roxmltree::{Document, Node};
use std::{env, fs::File, io::Read};

fn child<'a, 'b>(node: Node<'a, 'b>, name: &str) -> Option<Node<'a, 'b>> {
    node.children().find(|n| n.has_tag_name(name))
}

fn audit(xml: &str) -> Result<Vec<String>, String> {
    let doc = Document::parse(xml).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    let mut rows = Vec::new();
    if !matches!(root.tag_name().name(), "Events" | "Event") {
        return Err("Racine XML inattendue".into());
    }
    for event in root
        .descendants()
        .filter(|n| n.has_tag_name("Event") && (*n == root || n.parent() == Some(root)))
    {
        let sys = child(event, "System").ok_or("System absent")?;
        let provider = child(sys, "Provider")
            .and_then(|n| n.attribute("Name"))
            .ok_or("Provider absent")?;
        let text = |name| child(sys, name).and_then(|n| n.text()).unwrap_or("").trim();
        let id = text("EventID");
        let field = match (provider, id) {
            (_, "") => return Err("EventID absent".into()),
            ("Microsoft-Windows-Security-Auditing", "4698") => "TaskName",
            ("Microsoft-Windows-Sysmon", "11") => "TargetFilename",
            ("Microsoft-Windows-Sysmon", "13") => "TargetObject",
            _ => continue,
        };
        let mut fields = child(event, "EventData")
            .ok_or("EventData absent")?
            .children()
            .filter(|n| n.has_tag_name("Data") && n.attribute("Name") == Some(field));
        let value = fields
            .next()
            .and_then(|n| n.text())
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| format!("{field} absent ou vide"))?;
        if fields.next().is_some() {
            return Err(format!("{field} en double"));
        }
        let path = value.to_ascii_lowercase();
        let leaf = path.rsplit('\\').next().unwrap_or_default();
        let hit = match field {
            "TaskName" => leaf == "onedriveupdaterservice",
            "TargetFilename" => leaf == "onedriveupdaterservice.exe",
            _ => path.ends_with(
                r"\software\microsoft\windows\currentversion\run\onedriveupdaterservice",
            ),
        };
        let time = child(sys, "TimeCreated")
            .and_then(|n| n.attribute("SystemTime"))
            .unwrap_or("");
        let status = if hit { "INDICE" } else { "SANS_CORRESPONDANCE" };
        rows.push(format!(
            "{status} {provider}/{id} hôte={:?} date={time:?} record={:?} {field}={value:?}",
            text("Computer"),
            text("EventRecordID")
        ));
    }
    if rows.is_empty() {
        return Err("Aucun événement pris en charge".into());
    }
    Ok(rows)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os()
        .nth(1)
        .ok_or("Usage : vir32-audit export.xml")?;
    let mut xml = String::new();
    const LIMIT: u64 = 32 * 1024 * 1024;
    File::open(path)?.take(LIMIT + 1).read_to_string(&mut xml)?;
    if xml.len() as u64 > LIMIT {
        return Err("Export supérieur à 32 Mio".into());
    }
    for row in audit(&xml)? {
        println!("{row}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(provider: &str, id: &str, key: &str, value: &str) -> String {
        format!(
            r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event"><System><Provider Name="Microsoft-Windows-{provider}"/><EventID>{id}</EventID><EventRecordID>42</EventRecordID></System><EventData><Data Name="{key}">{value}</Data></EventData></Event>"#
        )
    }
    #[test]
    fn three_indicators() {
        let items = [
            sample(
                "Security-Auditing",
                "4698",
                "TaskName",
                r"\Lab\OneDriveUpdaterService",
            ),
            sample(
                "Sysmon",
                "11",
                "TargetFilename",
                r"C:\lab\OneDriveUpdaterService.EXE",
            ),
            sample(
                "Sysmon",
                "13",
                "TargetObject",
                r"HKU\Lab\Software\Microsoft\Windows\CurrentVersion\Run\OneDriveUpdaterService",
            ),
        ];
        let rows = audit(&format!("<Events>{}</Events>", items.concat())).unwrap();
        assert_eq!(rows.len(), 3);
        assert!(rows
            .iter()
            .all(|s| s.starts_with("INDICE ") && s.contains("42")));
    }
    #[test]
    fn near_matches() {
        for item in [
            sample(
                "Security-Auditing",
                "4698",
                "TaskName",
                "OtherOneDriveUpdaterService",
            ),
            sample(
                "Sysmon",
                "11",
                "TargetFilename",
                "OneDriveUpdaterService.exe.bak",
            ),
            sample(
                "Sysmon",
                "13",
                "TargetObject",
                r"HKU\Other\OneDriveUpdaterService",
            ),
        ] {
            assert!(audit(&item).unwrap()[0].starts_with("SANS_CORRESPONDANCE "));
        }
    }
    #[test]
    fn invalid_or_unsupported() {
        for item in [
            "<Event>",
            "<Events/>",
            &sample("Other", "11", "TargetFilename", "x"),
            &sample("Sysmon", "11", "Other", "x"),
        ] {
            assert!(audit(item).is_err());
        }
    }
}
