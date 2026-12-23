use std::collections::HashMap;

use crate::model::{sanitize_ident, ProjectModel};

/// Génère un véritable **MCD Merise** académique (rectangles Entités + attributs PK soulignés
/// + ovales Associations + cardinalités `0,n` / `1,1`) en SVG vectoriel pur Rust, 100 % hors-ligne.
pub fn generate_merise_mcd_svg(model: &ProjectModel) -> String {
    let entity_count = model.entities.len().max(1);
    let cols = if entity_count <= 2 { entity_count } else { 3 };
    let box_w: i32 = 210;
    let col_gap: i32 = 170;
    let row_gap: i32 = 140;
    let margin_x: i32 = 40;
    let margin_y: i32 = 64;

    let mut positions: HashMap<String, (i32, i32, i32, i32)> = HashMap::new();
    let mut max_x: i32 = 640;
    let mut max_y: i32 = 340;

    let mut entity_svg = String::new();

    for (idx, entity) in model.entities.iter().enumerate() {
        let col = (idx % cols) as i32;
        let row = (idx / cols) as i32;
        let attr_count = entity.attributes.len().clamp(1, 8) as i32;
        let box_h = 34 + attr_count * 18 + 10;
        let x = margin_x + col * (box_w + col_gap);
        let y = margin_y + row * (210 + row_gap);

        let key = sanitize_ident(&entity.name);
        positions.insert(key, (x, y, box_w, box_h));
        positions.insert(entity.name.to_lowercase(), (x, y, box_w, box_h));

        max_x = max_x.max(x + box_w + 50);
        max_y = max_y.max(y + box_h + 70);

        let title = escape_xml(&entity.name.to_uppercase());
        entity_svg.push_str(&format!(
            r##"  <g class="entity">
    <rect x="{x}" y="{y}" width="{box_w}" height="{box_h}" rx="4" fill="#FFFFFF" stroke="#111111" stroke-width="1.6"/>
    <rect x="{x}" y="{y}" width="{box_w}" height="28" rx="4" fill="#111111"/>
    <text x="{cx}" y="{ty}" text-anchor="middle" font-size="11.5" font-weight="700" fill="#FFFFFF">{title}</text>
"##,
            cx = x + box_w / 2,
            ty = y + 18,
        ));

        for (a_idx, attr) in entity.attributes.iter().take(8).enumerate() {
            let ay = y + 46 + (a_idx as i32) * 18;
            let text_deco = if attr.primary_key {
                r#" text-decoration="underline" font-weight="700""#
            } else {
                ""
            };
            let label = escape_xml(&format!("{} : {}", attr.name, attr.data_type));
            entity_svg.push_str(&format!(
                r##"    <text x="{ax}" y="{ay}" font-size="10"{text_deco} fill="#1A1A1A">{label}</text>
"##,
                ax = x + 10,
            ));
        }
        entity_svg.push_str("  </g>\n");
    }

    let mut assoc_svg = String::new();
    for (idx, assoc) in model.associations.iter().enumerate() {
        let Some(&(x1, y1, w1, h1)) = positions
            .get(&assoc.from_entity.to_lowercase())
            .or_else(|| positions.get(&sanitize_ident(&assoc.from_entity)))
        else {
            continue;
        };
        let Some(&(x2, y2, w2, h2)) = positions
            .get(&assoc.to_entity.to_lowercase())
            .or_else(|| positions.get(&sanitize_ident(&assoc.to_entity)))
        else {
            continue;
        };

        let c1x = x1 + w1 / 2;
        let c1y = y1 + h1 / 2;
        let c2x = x2 + w2 / 2;
        let c2y = y2 + h2 / 2;

        // Décalage vertical léger si plusieurs associations partagent un axe
        let offset_y = ((idx as i32) % 3 - 1) * 26;
        let mx = (c1x + c2x) / 2;
        let my = (c1y + c2y) / 2 + offset_y;

        let card1_x = (c1x + mx) / 2;
        let card1_y = (c1y + my) / 2 - 6;
        let card2_x = (c2x + mx) / 2;
        let card2_y = (c2y + my) / 2 - 6;

        let assoc_name = escape_xml(&assoc.name);
        let c_from = escape_xml(assoc.from_card.as_merise());
        let c_to = escape_xml(assoc.to_card.as_merise());

        assoc_svg.push_str(&format!(
            r##"  <g class="association">
    <line x1="{c1x}" y1="{c1y}" x2="{mx}" y2="{my}" stroke="#111111" stroke-width="1.3"/>
    <line x1="{mx}" y1="{my}" x2="{c2x}" y2="{c2y}" stroke="#111111" stroke-width="1.3"/>
    <ellipse cx="{mx}" cy="{my}" rx="56" ry="22" fill="#FFFFFF" stroke="#111111" stroke-width="1.5"/>
    <text x="{mx}" y="{mty}" text-anchor="middle" font-size="10.5" font-weight="700" fill="#111111">{assoc_name}</text>
    <rect x="{b1x}" y="{b1y}" width="28" height="15" rx="3" fill="#FFFFFF"/>
    <text x="{card1_x}" y="{card1_y}" text-anchor="middle" font-size="10" font-weight="700" fill="#111111">{c_from}</text>
    <rect x="{b2x}" y="{b2y}" width="28" height="15" rx="3" fill="#FFFFFF"/>
    <text x="{card2_x}" y="{card2_y}" text-anchor="middle" font-size="10" font-weight="700" fill="#111111">{c_to}</text>
  </g>
"##,
            mty = my + 4,
            b1x = card1_x - 14,
            b1y = card1_y - 11,
            b2x = card2_x - 14,
            b2y = card2_y - 11,
        ));
    }

    let project_title = escape_xml(&format!("MCD Merise — {}", model.name));
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {max_x} {max_y}" width="{max_x}" height="{max_y}" font-family="Segoe UI, Helvetica, Arial, sans-serif">
  <rect width="100%" height="100%" fill="#FFFFFF"/>
  <text x="24" y="34" font-size="15" font-weight="800" fill="#111111">{project_title}</text>
  <line x1="24" y1="42" x2="{line_end}" y2="42" stroke="#D4D4D4" stroke-width="1"/>
{assoc_svg}{entity_svg}</svg>
"##,
        line_end = max_x - 24,
    )
}

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}
