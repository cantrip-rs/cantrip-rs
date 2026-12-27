use cantrip_api::*;
use cantrip_mechanics::{spent, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "It gains first strike and haste until end of turn" (CR 611.2a, 613.1f): one effect that adds both.
fn gain_first_strike_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let gained = EffectKind::AddKeywords(Keywords::of(&[Keyword::FirstStrike, Keyword::Haste]));
    g.add_effect(item.object, item.object, gained, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ENTERS,
        gain_first_strike_and_haste,
        "When this creature enters, if mana from a Treasure was spent to cast it, it gains first strike and haste until end of turn.",
    )
    .condition(spent::mana_from_a_treasure_spent_to_cast_this)],
    mana_told_apart: ManaAsked::from(SourceKind::Treasure),
    ..oracle::JADED_SELL_SWORD
};
