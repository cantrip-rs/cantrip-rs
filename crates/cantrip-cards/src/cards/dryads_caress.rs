use cantrip_api::*;
use cantrip_mechanics::{effects, spent};
use cantrip_oracle as oracle;

/// "You gain 1 life for each creature on the battlefield. If {W} was spent to cast this spell, untap all creatures you control."
/// (CR 608.2c): the sentences are followed in order, so the life is counted first, then the untap is checked. Whether {W} was
/// spent is decided when the spell was cast (CR 601.2h), so `spent::one` reads the mana paid for the spell.
fn gain_life_per_creature_and_untap_if_w_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(&*g).len() as i32;
    effects::gain_life(g, item, creatures)?;
    g.end_sentence();
    if spent::one::<{ Mana::W as u8 }>(g, &Asker::spell(item.object, item.controller)) {
        effects::untap_all_creatures_you_control(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], gain_life_per_creature_and_untap_if_w_spent),
    ..oracle::DRYADS_CARESS
};
