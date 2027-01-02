use cantrip_api::*;
use cantrip_mechanics::{effects, triggers, your_turn};
use cantrip_oracle as oracle;

/// "Target player other than this artifact's owner" (CR 115.1): any player but the one who owns Crown of Doom. The owner is
/// read from the artifact the ability came from (`asker.source`).
fn player_other_than_the_owner(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    let Target::Player(p) = t else { return false };
    p != q.obj(asker.source).owner
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::creature_attacks_you_or_a_planeswalker_you_control),
            triggers::subject_gets::<2, 0>,
            "Whenever a creature attacks you or a planeswalker you control, it gets +2/+0 until end of turn.",
        ),
        ability(cost("{2}"), effects::target_player_gains_control_of_this, "{2}: Target player other than this artifact's owner gains control of it. Activate only during your turn.")
            .targets(&[target(player_other_than_the_owner)])
            .condition(your_turn),
    ],
    ..oracle::CROWN_OF_DOOM
};
