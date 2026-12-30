use cantrip_api::*;
use cantrip_mechanics::{effects, spent, targets};
use cantrip_oracle as oracle;

/// "Ribbons of Night deals 4 damage to target creature and you gain 4 life. If {U} was spent to cast this spell, draw a card."
/// The damage and the life gain are one sentence, so they happen together; if the target is no longer a legal target the whole spell
/// does nothing (CR 608.2b), so neither happens. The draw is a second sentence, checked after it (CR 608.2c), and it depends on
/// whether {U} was spent to cast the spell, decided on the cast (CR 601.2h).
fn damage_4_gain_4_and_draw_if_u_spent(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_first_target::<4>(g, item)?;
    effects::gain_life(g, item, 4)?;
    g.end_sentence();
    if spent::one::<{ Mana::U as u8 }>(g, &Asker::spell(item.object, item.controller)) {
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], damage_4_gain_4_and_draw_if_u_spent),
    ..oracle::RIBBONS_OF_NIGHT
};
