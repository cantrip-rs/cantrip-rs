use cantrip_api::*;
use cantrip_mechanics::{effects, spell_mastery, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature." (CR 701.8a) and "Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard,
/// you gain 2 life." (CR 608.2c): the condition is read as the spell resolves, after the destruction. The spell is still on the stack
/// at that point, so it does not count itself; only the other instants and sorceries in the graveyard do.
fn destroy_then_gain_2_if_spell_mastery(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_first_target(g, item)?;
    g.end_sentence();
    if spell_mastery(g, item.controller) {
        effects::gain_life_amount::<2>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], destroy_then_gain_2_if_spell_mastery),
    ..oracle::UNHOLY_HUNGER
};
