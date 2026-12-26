use std::collections::HashMap;

use crate::model::{sanitize_ident, ProjectModel};

/// Génère un véritable **MCD Merise** académique (rectangles Entités + attributs PK soulignés,
/// ovales Associations et cardinalités `0,n` / `1,1`) en SVG vectoriel pur Rust, 100 % hors-ligne.
///
/// Adapte automatiquement la grille (3, 4 ou 5 colonnes) et la hauteur dynamique par ligne pour
/// rester lisible de 3 à 35+ entités.
pub fn generate_merise_mcd_svg(model: &ProjectModel) -> String {
    let entity_count = model.entities.len().max(1);
    let cols = match entity_count {
        1..=2 => entity_count,
        3..=9 => 3,
        10..=16 => 4,
        _ => 5,
    };
    let box_w: i32 = if entity_count >= 17 { 220 } else { 215 };
    let col_gap: i32 = if entity_count >= 17 { 175 } else { 170 };
    let row_gap: i32 = if entity_count >= 17 { 155 } else { 145 };
    let margin_x: i32 = 44;
    let margin_y: i32 = 72;

    // Pré-calcul de la hauteur réelle de chaque ligne (aucun chevauchement vertical)
    let row_count = entity_count.div_ceil(cols);
    let mut row_heights = vec![120_i32; row_count];
    let mut box_heights = Vec::with_capacity(model.entities.len());
    for (idx, entity) in model.entities.iter().enumerate() {
        let visible_attrs = entity.attributes.len().clamp(1, 8) as i32;
        let has_overflow = entity.attributes.len() > 8;
        let box_h = 34 + visible_attrs * 18 + if has_overflow { 24 } else { 10 };
        box_heights.push(box_h);
        let row = idx / cols;
        if row < row_heights.len() {
            row_heights[row] = row_heights[row].max(box_h);
        }
    }

    let mut row_y = vec![margin_y; row_count];
    for r in 1..row_count {
        row_y[r] = row_y[r - 1] + row_heights[r - 1] + row_gap;
    }

    let mut positions: HashMap<String, (i32, i32, i32, i32)> = HashMap::new();
    let mut max_x: i32 = 720;
    let mut max_y: i32 = 380;

    let mut entity_svg = String::new();

    for (idx, entity) in model.entities.iter().enumerate() {
        let col = (idx % cols) as i32;
        let row = idx / cols;
        let box_h = box_heights[idx];
        let x = margin_x + col * (box_w + col_gap);
        let y = row_y[row];

        let key = sanitize_ident(&entity.name);
        positions.insert(key, (x, y, box_w, box_h));
        positions.insert(entity.name.to_lowercase(), (x, y, box_w, box_h));

        max_x = max_x.max(x + box_w + 56);
        max_y = max_y.max(y + box_h + 72);

        let title = escape_xml(&truncate_label(&entity.name.to_uppercase(), 24));
        entity_svg.push_str(&format!(
            r##"  <g class="entity">
    <rect x="{x}" y="{y}" width="{box_w}" height="{box_h}" rx="5" fill="#FFFFFF" stroke="#111111" stroke-width="1.6"/>
    <rect x="{x}" y="{y}" width="{box_w}" height="28" rx="5" fill="#111111"/>
    <text x="{cx}" y="{ty}" text-anchor="middle" font-size="11" font-weight="700" fill="#FFFFFF">{title}</text>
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
            let raw_label = format!("{} : {}", attr.name, attr.data_type);
            let label = escape_xml(&truncate_label(&raw_label, 30));
            entity_svg.push_str(&format!(
                r##"    <text x="{ax}" y="{ay}" font-size="10"{text_deco} fill="#1A1A1A">{label}</text>
"##,
                ax = x + 10,
            ));
        }
        if entity.attributes.len() > 8 {
            let extra = entity.attributes.len() - 8;
            let ay = y + 46 + 8 * 18;
            entity_svg.push_str(&format!(
                r##"    <text x="{ax}" y="{ay}" font-size="9.5" font-style="italic" fill="#6B7280">+ {extra} attribut(s)</text>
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

        // Décalage déterministe pour éviter la superposition des ovales sur les grands modèles
        let slot = (idx as i32) % 5 - 2;
        let offset_y = slot * 24;
        let offset_x = if (c1x - c2x).abs() < 40 { slot * 28 } else { 0 };
        let mx = (c1x + c2x) / 2 + offset_x;
        let my = (c1y + c2y) / 2 + offset_y;

        let card1_x = (c1x + mx) / 2;
        let card1_y = (c1y + my) / 2 - 5;
        let card2_x = (c2x + mx) / 2;
        let card2_y = (c2y + my) / 2 - 5;

        let assoc_name = escape_xml(&truncate_label(&assoc.name, 18));
        let c_from = escape_xml(assoc.from_card.as_merise());
        let c_to = escape_xml(assoc.to_card.as_merise());

        assoc_svg.push_str(&format!(
            r##"  <g class="association">
    <path d="M {c1x} {c1y} Q {mx} {my} {c2x} {c2y}" fill="none" stroke="#1F2937" stroke-width="1.25" opacity="0.82"/>
    <ellipse cx="{mx}" cy="{my}" rx="58" ry="20" fill="#FFFFFF" stroke="#111111" stroke-width="1.4"/>
    <text x="{mx}" y="{mty}" text-anchor="middle" font-size="10" font-weight="700" fill="#111111">{assoc_name}</text>
    <rect x="{b1x}" y="{b1y}" width="28" height="15" rx="3" fill="#FFFFFF" stroke="#E5E7EB" stroke-width="0.6"/>
    <text x="{card1_x}" y="{card1_y}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#111111">{c_from}</text>
    <rect x="{b2x}" y="{b2y}" width="28" height="15" rx="3" fill="#FFFFFF" stroke="#E5E7EB" stroke-width="0.6"/>
    <text x="{card2_x}" y="{card2_y}" text-anchor="middle" font-size="9.5" font-weight="700" fill="#111111">{c_to}</text>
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
    let meta_badge = escape_xml(&format!(
        "{} entités · {} associations",
        model.entities.len(),
        model.associations.len()
    ));
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {max_x} {max_y}" width="{max_x}" height="{max_y}" font-family="Segoe UI, Helvetica, Arial, sans-serif">
  <rect width="100%" height="100%" fill="#FFFFFF"/>
  <text x="24" y="34" font-size="15" font-weight="800" fill="#111111">{project_title}</text>
  <text x="{meta_x}" y="34" text-anchor="end" font-size="11" font-weight="600" fill="#52525B">{meta_badge}</text>
  <line x1="24" y1="46" x2="{line_end}" y2="46" stroke="#D4D4D4" stroke-width="1"/>
{assoc_svg}{entity_svg}</svg>
"##,
        meta_x = max_x - 24,
        line_end = max_x - 24,
    )
}

fn truncate_label(input: &str, max_chars: usize) -> String {
    let mut chars = input.chars();
    let collected: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{collected}…")
    } else {
        collected
    }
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
