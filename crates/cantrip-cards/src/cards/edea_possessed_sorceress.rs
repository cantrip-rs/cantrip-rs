use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Return it to the battlefield under its owner's control and you draw a card." (CR 400.7, 608.2c): the card is drawn whether or not
/// anything returns, a token not.
fn return_it_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(card) = item.subject.object().and_then(|died| g.found_after_move(died)) {
        let owner = g.obj(card).owner;
        g.put_onto_battlefield(card, owner, false)?;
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
            when_asked(EventMask::ZONE_CHANGE, triggers::creature_you_control_but_dont_own_dies),
            return_it_and_draw,
            "Whenever a creature you control but don't own dies, return it to the battlefield under its owner's control and you draw a card.",
        ),
    ],
    ..oracle::EDEA_POSSESSED_SORCERESS
};
