use cantrip_api::*;
use cantrip_mechanics::{combat, convert, effects, excess, history, living_metal::LIVING_METAL, more_than_meets_the_eye, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Your opponents can't cast spells during combat" (CR 601.3, 506.1): any combat phase, whoever's turn it is.
fn opponents_cant_cast_during_combat(q: &dyn Query, asker: &Asker, caster: PlayerId, _: Zone) -> bool {
    !(combat::during_combat(q) && q.state().opponents(asker.controller).any(|p| p == caster))
}

/// "You may convert Megatron. If you do, add {C} for each 1 life your opponents have lost this turn" (CR 608.2c, 106.4): the life of
/// opponents who have since left the game counts too.
fn convert_for_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if convert::may_convert_self(g, item)? {
        let lost: u32 = history::life_lost_by_opponents_this_turn(g.state(), g.history(), item.controller);
        g.add_mana(item.controller, Mana::C, lost);
    }
    Ok(())
}

/// "You may sacrifice another artifact. When you do, ..." (CR 603.12): the damage is the sacrificed artifact's mana value as it last
/// was on the battlefield (CR 608.2h), carried by the reflexive ability.
fn may_sacrifice_an_artifact(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let sacrificed = effects::may_sacrifice(g, item.controller, item.object, select::another_artifact_permanents(select::up_to(1)))?;
    if let Some(&artifact) = sacrificed.objects().first() {
        let amount = history::mana_value_of_sacrificed_permanent(g, artifact);
        g.reflexive_trigger_counted(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None, amount);
    }
    Ok(())
}

/// "If excess damage would be dealt to that creature this way, instead that damage is dealt to that creature's controller and you
/// convert Megatron" (CR 120.4a).
fn damage_and_excess(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    if excess::damage_with_excess_to_its_controller(g, item.object, creature, item.x) > 0 {
        convert::convert_self(g, item)?;
    }
    Ok(())
}

pub static BACK: CardDef = CardDef {
    statics: &[LIVING_METAL],
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        may_sacrifice_an_artifact,
        "Whenever Megatron attacks, you may sacrifice another artifact. When you do, Megatron deals damage equal to the sacrificed artifact's mana value to target creature. If excess damage would be dealt to that creature this way, instead that damage is dealt to that creature's controller and you convert Megatron.",
    )],
    delayed: &[delayed_trigger(
        damage_and_excess,
        "When you do, Megatron deals damage equal to the sacrificed artifact's mana value to target creature. If excess damage would be dealt to that creature this way, instead that damage is dealt to that creature's controller and you convert Megatron.",
    )
    .targets(&[targets::CREATURE])],
    ..oracle::MEGATRON_DESTRUCTIVE_FORCE
};

pub static CARD: CardDef = CardDef {
    ways: &[more_than_meets_the_eye::way(mana("{1}{R}{W}{B}"), "More Than Meets the Eye {1}{R}{W}{B} (You may cast this card converted for {1}{R}{W}{B}.)")],
    cast_rules: &[opponents_cant_cast_during_combat],
    abilities: &[triggered(
        triggers::EACH_OF_YOUR_POSTCOMBAT_MAIN_PHASES,
        convert_for_mana,
        "At the beginning of each of your postcombat main phases, you may convert Megatron. If you do, add {C} for each 1 life your opponents have lost this turn.",
    )],
    back: Some(&BACK),
    ..oracle::MEGATRON_TYRANT
};
