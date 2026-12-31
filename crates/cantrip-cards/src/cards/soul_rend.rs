use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Destroy target creature if it's white. A creature destroyed this way can't be regenerated. Draw a card at the beginning of
/// the next turn's upkeep." (CR 608.2h, 701.8a, 701.19c, 603.7): the colour is read as the spell resolves (the ruling), through
/// its words (CR 612.2), and the card is drawn either way.
fn rend(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0)
        && g.chars(creature).colors.has(g.words(item.object).color(Color::White))
    {
        g.destroy_no_regen(creature);
    }
    g.end_sentence();
    g.delayed_trigger(DelayedWhen::StepOfNextTurn { step: Step::Upkeep, of: None }, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], rend),
    delayed: &[delayed_trigger(|g, item| effects::draw(g, item, 1), "Draw a card at the beginning of the next turn's upkeep.")],
    ..oracle::SOUL_REND
};
