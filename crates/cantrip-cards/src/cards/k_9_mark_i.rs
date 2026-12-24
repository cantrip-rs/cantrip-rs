use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "As long as K-9 is untapped, other legendary creatures you control" (CR 604.1, 205.4a): the creatures its controller controls but K-9
/// itself that are legendary as the earlier layers made them, while K-9 is untapped.
fn other_legendary_creatures_you_control_while_untapped(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    !q.state().obj(source).tapped && so_far.supertypes.legendary && statics::other_creatures_you_control(q, source, affected, so_far)
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{1}{U}, {T}"),
        effects::target_creature_cant_be_blocked_this_turn,
        "Affirmative \u{2014} {1}{U}, {T}: Target legendary creature can't be blocked this turn.",
    )
    .targets(&[targets::LEGENDARY_CREATURE])],
    delayed: &[triggers::ward::<1>("Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)")],
    statics: &[static_ability(
        Layer::Ability,
        other_legendary_creatures_you_control_while_untapped,
        statics::grant_delayed_ability,
        "Negative \u{2014} As long as K-9 is untapped, other legendary creatures you control have ward {1}.",
    )],
    ..oracle::K_9_MARK_I
};
