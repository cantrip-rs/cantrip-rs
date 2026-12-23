use cantrip_api::*;
use cantrip_mechanics::{attach, delayed, statics, targets, triggers::ATTACHED_CREATURE_DIES_ABOUT_IT};
use cantrip_oracle as oracle;

/// "An Aura that enters without being cast chooses what it enchants as it enters" (CR 303.4f): its controller chooses the host.
static AS_AN_AURA: EntersAs = EntersAs { aura: true, ..EntersAs::NONE };

/// "When enchanted creature dies, return this card to the battlefield at the beginning of the next end step": the Aura has gone
/// to the graveyard as a state-based action (CR 303.4c, 704.5m), so it is the card that became there, found from the Aura as it
/// was and the creature (the ability's subject) it left with (CR 400.7f, 603.10a), as Angelic Destiny finds it.
fn return_this_at_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    if let Some(&this) = g.found_aura_after_enchanted_left(item.object, creature).first() {
        delayed::at_next_end_step(g, item, 0, Target::Object(this));
    }
    Ok(())
}

/// "Return this card to the battlefield": it returns only if it is still in its owner's graveyard as the delayed ability
/// resolves (a card that has left it since stays where it went, as Angelic Destiny's ruling says). It enters under the control of
/// this ability's controller, whoever owns it (CR 110.2a), who chooses what it enchants (CR 303.4f); with no legal object it stays
/// in the graveyard (CR 303.4g).
fn return_it_to_the_battlefield_as_an_aura(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    if !g.state().zone(Zone::graveyard(g.obj(card).owner)).contains(&card) {
        return Ok(());
    }
    g.put_onto_battlefield_as(card, item.controller, item, &AS_AN_AURA)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    abilities: &[triggered(
        ATTACHED_CREATURE_DIES_ABOUT_IT,
        return_this_at_next_end_step,
        "When enchanted creature dies, return this card to the battlefield at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(return_it_to_the_battlefield_as_an_aura, "Return this card to the battlefield.")],
    statics: &[
        static_ability(Layer::Ability, attach::attached_object, statics::have_deathtouch, "Enchanted creature gets +1/+1, has deathtouch, and is goaded."),
        static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, "Enchanted creature gets +1/+1, has deathtouch, and is goaded.").continues(),
    ],
    goads: &[attach::attached_to_it],
    ..oracle::GHOULISH_IMPETUS
};
