use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Cataclysmic Prospecting deals X damage to each creature. For each mana from a Desert spent to cast this spell, create a tapped
/// Treasure token" (CR 120.3, 106.3, 111.10a): the mana of any source that was a Desert as it made it. A copy of the spell was not
/// cast, so nothing was spent on it (CR 707.10).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature(g, item, item.x);
    g.end_sentence();
    let spent = g.history().mana_from_spent_to_cast(item.object, SourceKind::Desert);
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, spent, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    mana_told_apart: ManaAsked::from(SourceKind::Desert),
    ..oracle::CATACLYSMIC_PROSPECTING
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
