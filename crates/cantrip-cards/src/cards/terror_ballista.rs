use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets, triggers::THIS_ATTACKS, unearth};
use cantrip_oracle as oracle;

/// "You may sacrifice another creature. When you do, destroy target creature an opponent controls" (CR 603.12, 608.2c-d): the
/// sacrifice is chosen as the attack trigger resolves and may be declined; only if a creature was really sacrificed is the
/// reflexive ability created, and its target is chosen then. `effects::may_sacrifice_when_you_do` fires the card's first
/// delayed ability, which is unearth's exile here.
fn sacrifice_another_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = g.card_id(&CARD);
    if !effects::may_sacrifice(g, item.controller, item.object, select::another_creature_permanents(select::up_to(1)))?.is_empty() {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 1), Target::None);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ATTACKS,
            sacrifice_another_creature,
            "Whenever this creature attacks, you may sacrifice another creature. When you do, destroy target creature an opponent controls.",
        ),
        unearth::ability(mana("{3}{B}{B}"), "Unearth {3}{B}{B}"),
    ],
    delayed: &[
        unearth::EXILE,
        delayed_trigger(effects::destroy_first_target, "When you do, destroy target creature an opponent controls.")
            .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
    ],
    ..oracle::TERROR_BALLISTA
};
