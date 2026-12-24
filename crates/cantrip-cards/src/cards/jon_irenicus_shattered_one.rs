use cantrip_api::*;
use cantrip_mechanics::{effects, goad, targets, triggers};
use cantrip_oracle as oracle;

/// "At the beginning of your end step, target opponent gains control of up to one target creature you control. Put two +1/+1
/// counters on it and tap it. It's goaded for the rest of the game and it gains "This creature can't be sacrificed."" The
/// opponent is slot 0 and the creature slot 1. If no creature was chosen (CR 115.1), nothing happens. If the opponent is no
/// longer legal (CR 608.2b), the creature stays with its controller and still gets the counters, the tap, the goad and the
/// keyword. The control change lasts for good (CR 611.2a); the goad is the ability's controller's and lasts for the rest of
/// the game (CR 701.15b, 611.2a); the sacrifice ban is the keyword the creature gains for good (CR 101.2, 701.21a, 613.1f).
fn hand_over_and_goad(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 1) else { return Ok(()) };
    if let Some(opponent) = targets::player(g, item, 0) {
        g.gain_control(item.object, creature, opponent, Duration::Indefinite);
    }
    instruction(g, |g| {
        g.add_counters(creature, CounterKind::PlusOne, 2);
        g.tap(creature);
    });
    instruction(g, |g| {
        goad::goad_for(g, item, creature, Duration::Indefinite);
        g.add_effect(
            item.object,
            creature,
            EffectKind::AddKeywords(Keywords::of(&[Keyword::CantBeSacrificed])),
            Duration::Indefinite,
        );
    });
    Ok(())
}

/// "Whenever a creature you own but don't control attacks" (CR 508.1, 108.3): one trigger for each such attacker, judged as the
/// attack is declared. Its owner is the ability's controller and another player controls it.
fn creature_you_own_but_dont_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. }
            if q.obj(*attacker).owner == me.controller && q.controller(*attacker) != me.controller =>
        {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

/// "you draw a card" (CR 121.1): the ability's controller draws one.
fn draw_a_card(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            hand_over_and_goad,
            "At the beginning of your end step, target opponent gains control of up to one target creature you control. Put two +1/+1 counters on it and tap it. It's goaded for the rest of the game and it gains \"This creature can't be sacrificed.\" (It attacks each combat if able and attacks a player other than you if able.)",
        )
        .targets(&[targets::OPPONENT, targets::CREATURE_YOU_CONTROL.optional()]),
        triggered(
            when_asked(EventMask::ATTACKS, creature_you_own_but_dont_control_attacks),
            draw_a_card,
            "Whenever a creature you own but don't control attacks, you draw a card.",
        ),
    ],
    ..oracle::JON_IRENICUS_SHATTERED_ONE
};
