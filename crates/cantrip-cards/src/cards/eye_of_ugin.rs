use cantrip_api::*;
use cantrip_mechanics::{cost_reduction, lands, library, select};
use cantrip_oracle as oracle;

/// "Colorless Eldrazi spells you cast cost {2} less to cast." (CR 601.2f, 118.7a, 105.2c): a spell of any card type that is both
/// colorless and an Eldrazi as it is cast, so one with devoid counts (CR 702.114a). Only generic mana is taken off, never a colored or
/// {C} symbol.
fn colorless_eldrazi_spells_cost_2_less(q: &dyn Query, source: ObjectId, player: PlayerId, costed: Costed, targets: &[Target]) -> CostDelta {
    match costed {
        Costed::Spell(spell) if q.chars(spell).colors.is_empty() => {
            cost_reduction::subtype_spells_you_cast::<2, { lands::sub(Subtype::Eldrazi) }>(q, source, player, costed, targets)
        }
        _ => CostDelta::NONE,
    }
}

/// "Search your library for a colorless creature card, reveal it, put it into your hand, then shuffle." (CR 701.23, 701.20a,
/// 701.24): an artifact creature or a creature with devoid is one too; the card may be left unfound (CR 701.23b).
fn search_for_a_colorless_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::creature_cards(select::up_to(1)).with(select::COLORLESS).called("colorless creature");
    library::find_to_hand(g, item.controller, item.object, rule, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}, {T}"),
        search_for_a_colorless_creature,
        "{7}, {T}: Search your library for a colorless creature card, reveal it, put it into your hand, then shuffle.",
    )],
    cost_changes: &[colorless_eldrazi_spells_cost_2_less],
    ..oracle::EYE_OF_UGIN
};
