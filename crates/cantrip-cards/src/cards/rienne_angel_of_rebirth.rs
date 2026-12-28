use cantrip_api::*;
use cantrip_mechanics::{delayed, statics, triggers};
use cantrip_oracle as oracle;

/// Multicolored: two or more colors (CR 105.2b).
fn multicolored(colors: ColorSet) -> bool {
    !colors.is_empty() && !colors.is_monocolored()
}

/// "Other multicolored creatures you control" (CR 613.4c).
fn other_multicolored_creatures_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source
        && so_far.is(CardType::Creature)
        && multicolored(so_far.colors)
        && q.state().obj(affected).controller == q.state().obj(source).controller
}

/// "Whenever another multicolored creature you control dies" (CR 700.4, 603.10a, 105.2): as it last was on the battlefield,
/// about it, so that "it" finds the card it became.
fn another_multicolored_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::Another, event, |q, old| {
        let chars = q.chars(old);
        chars.is(CardType::Creature) && multicolored(chars.colors)
    })?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}

// Flying is the core's, read from the card's JSON.
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_multicolored_creatures_you_control,
        statics::plus_pt::<1, 0>,
        "Other multicolored creatures you control get +1/+0.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_multicolored_creature_you_control_dies),
        delayed::at_next_end_step_about_what_it_became::<0>,
        "Whenever another multicolored creature you control dies, return it to its owner's hand at the beginning of the next end step.",
    )],
    delayed: &[delayed_trigger(delayed::return_carried_to_hand, "Return it to its owner's hand at the beginning of the next end step.")],
    ..oracle::RIENNE_ANGEL_OF_REBIRTH
};
