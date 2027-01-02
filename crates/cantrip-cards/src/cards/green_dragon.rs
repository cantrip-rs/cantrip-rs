use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature an opponent controls is dealt damage" (CR 120.2, 603.2c): a creature, judged as it is dealt the damage,
/// that an opponent of the ability's controller controls. It is the trigger's subject.
fn an_opponents_creature_dealt_damage(q: &dyn Query, asker: &Asker, dealt: &DamageDealt) -> bool {
    matches!(dealt.target, Target::Object(hurt) if q.chars(hurt).is(CardType::Creature)
        && q.state().opponents(asker.controller).any(|o| o == q.controller(hurt)))
}

/// "Poison Breath - When this creature enters, until end of turn, whenever a creature an opponent controls is dealt damage,
/// destroy it." (CR 603.7b, 611.2a): a delayed triggered ability lasting the turn, which the source's leaving doesn't end (the
/// ruling).
fn poison_breath(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.delayed_trigger(DelayedWhen::ThisTurn, item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        poison_breath,
        "Poison Breath \u{2014} When this creature enters, until end of turn, whenever a creature an opponent controls is dealt damage, destroy it.",
    )],
    delayed: &[triggered(
        when_dealt_damage(an_opponents_creature_dealt_damage),
        effects::destroy_subject,
        "Whenever a creature an opponent controls is dealt damage, destroy it.",
    )],
    ..oracle::GREEN_DRAGON
};
