use cantrip_api::*;
use cantrip_mechanics::{damage_target, domain, lands, targets};
use cantrip_oracle as oracle;

/// Domain: "Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle. Exploding Borders deals X
/// damage to target player or planeswalker, where X is the number of basic land types among lands you control." The search comes first,
/// so the land it finds counts toward X. If the target has become illegal the spell does not resolve (CR 608.2b), and nothing is searched.
fn search_then_damage_by_domain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    lands::search_basic_land_to_battlefield(g, item.controller, item.object, true)?;
    let types = domain::count(g, item.controller) as u32;
    damage_target(g, item, 0, types);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER_OR_PLANESWALKER], search_then_damage_by_domain), ..oracle::EXPLODING_BORDERS };
