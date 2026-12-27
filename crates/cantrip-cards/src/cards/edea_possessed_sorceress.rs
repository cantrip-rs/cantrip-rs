use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control but don't own dies" (CR 108.3, 603.10a, 700.4), about that creature: its controller as it last was
/// on the battlefield.
fn creature_you_control_but_dont_own_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::creature_you_control_dies(q, me, event)?;
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).owner != me.controller => Fired::about(Target::Object(*old)),
        _ => None,
    }
}

/// "Return it to the battlefield under its owner's control and you draw a card." (CR 400.7e, 608.2c): every card of a merged creature
/// returns (CR 731.3c). The card is drawn whether or not anything returns, as a token doesn't (CR 111.8).
fn return_it_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(died) = item.subject {
        effects::return_what_it_became(g, died, false, &[])?;
    }
    g.draw(item.controller, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            effects::gain_control_untap_haste_until_end_of_turn,
            "At the beginning of combat on your turn, gain control of target creature an opponent controls until end of turn. Untap that creature. It gains haste until end of turn.",
        )
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_you_control_but_dont_own_dies),
            return_it_and_draw,
            "Whenever a creature you control but don't own dies, return it to the battlefield under its owner's control and you draw a card.",
        ),
    ],
    ..oracle::EDEA_POSSESSED_SORCERESS
};
