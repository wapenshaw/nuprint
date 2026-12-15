//! The Inspect dialog's view of a device: its Bluetooth services, each holding its
//! characteristics, as a tree whose rows describe themselves in a hover card.

use std::rc::Rc;

use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::tree::{TreeEntry, TreeItem, tree};
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, SharedString, div};
use nuprint_core::api::DeviceInspection;

use super::widgets::*;
use crate::assets::AppIcon;
use crate::state::Inspected;
use crate::theme::{Palette, Tone, dp};

/// The tree's rows: each service, expanded, holding its characteristics. A service's id is its
/// index; a characteristic's is "service/characteristic".
pub(crate) fn gatt_items(inspection: &DeviceInspection) -> Vec<TreeItem> {
    inspection
        .services
        .iter()
        .enumerate()
        .map(|(s, service)| {
            TreeItem::new(s.to_string(), short_uuid(&service.uuid)).expanded(true).children(
                service
                    .characteristics
                    .iter()
                    .enumerate()
                    .map(|(c, ch)| TreeItem::new(format!("{s}/{c}"), short_uuid(&ch.uuid))),
            )
        })
        .collect()
}

/// The inspected device's services as a tree.
pub(super) fn gatt_tree(view: &Inspected, p: &Palette) -> AnyElement {
    let inspection = Rc::new(view.inspection.clone());
    let p = *p;
    tree(&view.tree, move |ix, entry, _, _, _| gatt_row(ix, entry, &inspection, &p)).into_any_element()
}

fn gatt_row(ix: usize, entry: &TreeEntry, inspection: &DeviceInspection, p: &Palette) -> ListItem {
    let id = entry.item().id.as_ref();
    let (service, characteristic): (usize, Option<usize>) = match id.split_once('/') {
        Some((s, c)) => (s.parse().unwrap_or(0), c.parse().ok()),
        None => (id.parse().unwrap_or(0), None),
    };
    let Some(svc) = inspection.services.get(service) else { return ListItem::new(ix) };
    let (uuid, properties, kind) = match characteristic.and_then(|c| svc.characteristics.get(c)) {
        // "write_without_response" reads as "write without response".
        Some(ch) => (ch.uuid.clone(), ch.properties.iter().map(|p| p.replace('_', " ")).collect(), "Characteristic"),
        None => (svc.uuid.clone(), Vec::new(), "Service"),
    };
    let (name, about) = known(&uuid).unwrap_or(("Unknown", "Not a standard Bluetooth item NuPrint recognises."));
    let summary = match characteristic {
        Some(_) => properties.join(", "),
        None => plural_items(svc.characteristics.len()),
    };
    let card = Card { kind, name, about, uuid: uuid.clone(), properties };
    let p2 = *p;
    let disclosure = if entry.is_folder() {
        icon(if entry.is_expanded() { AppIcon::Chevron } else { AppIcon::ChevronRight }, 14., p.ink_muted)
            .into_any_element()
    } else {
        div().w(dp(14.)).into_any_element()
    };
    ListItem::new(ix).py(dp(3.)).child(
        h_flex()
            .w_full()
            .pl(dp(16. * entry.depth() as f32))
            .gap(dp(8.))
            .child(disclosure)
            .child(
                HoverCard::new(SharedString::from(format!("gatt-{id}")))
                    .trigger(
                        h_flex()
                            .gap(dp(8.))
                            .child(div().font_weight(gpui_kit::FontWeight::SEMIBOLD).child(short_uuid(&uuid)))
                            .child(div().text_color(p.ink_muted).child(name)),
                    )
                    .content(move |_, _, _| card.render(&p2)),
            )
            .child(div().flex_1())
            .child(div().text_size(dp(12.)).text_color(p.ink_faint).child(summary)),
    )
}

/// What a row's hover card says about it.
#[derive(Clone)]
struct Card {
    kind: &'static str,
    name: &'static str,
    about: &'static str,
    uuid: String,
    properties: Vec<String>,
}

impl Card {
    fn render(&self, p: &Palette) -> impl IntoElement + use<> {
        v_flex()
            .w(dp(320.))
            .gap(dp(6.))
            .child(small(self.kind, p))
            .child(strong(self.name, p))
            .child(div().text_size(dp(12.)).text_color(p.ink_muted).child(self.uuid.clone()))
            .child(muted(self.about, p))
            .when(!self.properties.is_empty(), |d| {
                d.child(
                    h_flex()
                        .flex_wrap()
                        .gap(dp(4.))
                        .children(self.properties.iter().map(|prop| badge(prop.clone(), Tone::Neutral, p))),
                )
            })
    }
}

fn plural_items(n: usize) -> String {
    crate::labels::plural(n, "characteristic", "characteristics")
}

/// A 16-bit Bluetooth UUID, written as four hex digits, when the UUID is one; otherwise the
/// whole UUID.
fn short_uuid(uuid: &str) -> String {
    match uuid16(uuid) {
        Some(short) => format!("{short:04X}"),
        None => uuid.to_owned(),
    }
}

fn uuid16(uuid: &str) -> Option<u16> {
    let lower = uuid.to_ascii_lowercase();
    let rest = lower.strip_prefix("0000")?;
    let (short, base) = rest.split_at_checked(4)?;
    (base == "-0000-1000-8000-00805f9b34fb").then(|| u16::from_str_radix(short, 16).ok()).flatten()
}

/// Names and purposes of the standard items printers commonly have, and of the SC03h's own.
fn known(uuid: &str) -> Option<(&'static str, &'static str)> {
    Some(match uuid16(uuid)? {
        0x1800 => ("Generic Access", "Standard: the device's name and appearance."),
        0x1801 => ("Generic Attribute", "Standard: tells the computer when the device's services change."),
        0x180A => ("Device Information", "Standard: the maker, model and firmware names."),
        0x180F => ("Battery", "Standard: the battery level."),
        0x2A00 => ("Device Name", "Standard: the name the device gives itself."),
        0x2A01 => ("Appearance", "Standard: what kind of device this is."),
        0x2A04 => ("Connection Parameters", "Standard: the connection timing the device prefers."),
        0x2A05 => ("Service Changed", "Standard: announces changes to the services."),
        0x2A19 => ("Battery Level", "Standard: the battery level in percent."),
        0x2A24 => ("Model Number", "Standard: the model the maker gives it."),
        0x2A25 => ("Serial Number", "Standard: the device's serial number."),
        0x2A26 => ("Firmware Revision", "Standard: the firmware version."),
        0x2A27 => ("Hardware Revision", "Standard: the hardware version."),
        0x2A28 => ("Software Revision", "Standard: the software version."),
        0x2A29 => ("Manufacturer Name", "Standard: the maker's name."),
        0xAE30 => ("Print service", "On SC03h printers, the service NuPrint prints through."),
        0xAF30 => ("Advertised service", "SC03h printers advertise this one, but print through AE30."),
        0xAE01 => ("Print data", "On SC03h printers, NuPrint writes print commands here."),
        0xAE02 => ("Printer status", "On SC03h printers, status and pause or resume requests arrive here."),
        0xAE04 => ("Notifications", "On SC03h printers, a second channel NuPrint listens to."),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_only_bluetooth_base_uuids() {
        assert_eq!(short_uuid("0000ae30-0000-1000-8000-00805f9b34fb"), "AE30");
        assert_eq!(short_uuid("0000AE01-0000-1000-8000-00805F9B34FB"), "AE01");
        let custom = "49535343-fe7d-4ae5-8fa9-9fafd205e455";
        assert_eq!(short_uuid(custom), custom);
    }
}
