use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Target opponent or battle" (CR 115.1).
fn opponent_or_battle(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    t.player().is_some_and(|p| p != asker.controller) || t.object().is_some_and(|id| q.is_on_battlefield(id) && q.chars(id).is(CardType::Battle))
}

/// "Ayara deals X damage to target opponent or battle and you gain X life, where X is the sacrificed permanent's mana value"
/// (CR 202.3, 608.2h): the mana value it had as it last was on the battlefield.
fn drain_the_sacrificed_mana_value(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = g.cost_objects(item).iter().map(|&id| g.mana_value(id)).sum();
    g.damage(item.object, item.target(0), x);
    g.gain_life(item.controller, x as i32);
    Ok(())
}

/// "Return up to one target artifact or creature card from your graveyard to the battlefield. It gains haste. Exile it at the
/// beginning of the next end step." (CR 603.7c, 400.7): the delayed exile finds only that object.
fn return_until_the_next_end_step(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if g.is_on_battlefield(returned) {
        effects::gain_haste(g, item.object, returned);
        delayed::at_next_end_step(g, item, 0, Target::Object(returned));
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        triggers::BEGINNING_OF_YOUR_COMBAT,
        return_until_the_next_end_step,
        "At the beginning of combat on your turn, return up to one target artifact or creature card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step.",
    )
    .targets(&[targets::ARTIFACT_OR_CREATURE_CARD_IN_YOUR_GRAVEYARD.optional()])],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::AYARA_FURNACE_QUEEN
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP.and(sacrifice(1, targets::filters::another_creature_or_artifact)),
            drain_the_sacrificed_mana_value,
            "{T}, Sacrifice another creature or artifact: Ayara deals X damage to target opponent or battle and you gain X life, where X is the sacrificed permanent's mana value.",
        )
        .targets(&[target(opponent_or_battle)]),
        ability(cost("{5}{R/P}"), effects::transform_self, "{5}{R/P}: Transform Ayara. Activate only as a sorcery.").sorcery_speed(),
    ],
    back: Some(&BACK),
    ..oracle::AYARA_WIDOW_OF_THE_REALM
};
