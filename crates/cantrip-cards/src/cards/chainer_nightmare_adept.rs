use cantrip_api::*;
use cantrip_mechanics::{cast_from_your_graveyard, history};
use cantrip_oracle as oracle;

/// "You may cast a creature spell from your graveyard this turn" (CR 601.3, 611.2a): the ability gives its controller a way to cast
/// one, for the turn (`CardDef::lasting_ways`, `once`), that does not end if Chainer leaves. It chooses no card: the permission is
/// for a creature spell cast later, so a card put into the graveyard afterwards counts, and each activation gives one cast.
fn you_may_cast_a_creature_spell_from_your_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.give_a_way_this_turn(item, item.controller, 0, true);
    Ok(())
}

/// "Whenever a nontoken creature you control enters, if you didn't cast it from your hand" (CR 603.2, 603.4): the creature that
/// entered is the subject. One put onto the battlefield was not cast, and one another player cast was not cast by you, so both count,
/// and so does Chainer himself. How it was cast is settled by the time it enters, so the "if" can't change before the ability resolves.
fn nontoken_creature_you_control_enters_not_cast_from_hand(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { new, to, .. }
            if to.is(ZoneKind::Battlefield)
                && q.controller(*new) == me.controller
                && q.chars(*new).is(CardType::Creature)
                && !q.obj(*new).token
                && !history::you_cast_it_from_your_hand(q, *new, me.controller) =>
        {
            Fired::about(Target::Object(*new))
        }
        _ => None,
    }
}

/// "It gains haste until your next turn" (CR 611.2a): the creature the trigger is about, until the ability's controller's next turn
/// begins, whoever controls the creature by then.
fn it_gains_haste_until_your_next_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(creature) = item.subject {
        g.add_effect(
            item.object,
            creature,
            EffectKind::AddKeywords(Keywords::of(&[Keyword::Haste])),
            Duration::UntilNextTurnOf(item.controller),
        );
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            discard_cards(1),
            you_may_cast_a_creature_spell_from_your_graveyard,
            "Discard a card: You may cast a creature spell from your graveyard this turn. Activate only once each turn.",
        )
        .once_each_turn(),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, nontoken_creature_you_control_enters_not_cast_from_hand),
            it_gains_haste_until_your_next_turn,
            "Whenever a nontoken creature you control enters, if you didn't cast it from your hand, it gains haste until your next turn.",
        ),
    ],
    lasting_ways: &[GrantedWay {
        text: "You may cast a creature spell from your graveyard this turn.",
        cost: cast_from_your_graveyard::card_of_type::<{ CardType::Creature as u8 }>,
        permission: true,
        ..GrantedWay::CAST
    }],
    ..oracle::CHAINER_NIGHTMARE_ADEPT
};
