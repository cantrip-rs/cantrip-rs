use cantrip_api::*;
use cantrip_mechanics::max_speed::itself_at_max_speed;
use cantrip_mechanics::start_your_engines::has_max_speed;
use cantrip_mechanics::{effects, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever Tsagan attacks, creatures you control get +1/+0 until end of turn for each creature you control with first strike or
/// double strike." The count is made once as the ability resolves (CR 608.2h, 611.2c), Tsagan itself among the creatures counted
/// while it has double strike; the pump then goes to the creatures you control as it resolves.
fn pump_for_each_first_or_double_striker(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let strikers = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| {
            let chars = g.chars(id);
            chars.is(CardType::Creature) && (chars.keywords.has(Keyword::FirstStrike) || chars.keywords.has(Keyword::DoubleStrike))
        })
        .count() as i32;
    effects::pump_creatures_you_control(g, item, strikers, 0);
    Ok(())
}

/// "Other creatures you control" (CR 613.1f) while the source's controller has max speed (CR 702.178a): the first-strike grant of
/// Tsagan's Max speed line. It is a static ability of Tsagan alone, so a creature that stops being yours loses it with control.
fn other_creatures_you_control_at_max_speed(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::other_creatures_you_control(q, source, affected, so_far) && has_max_speed(q.state(), q.state().obj(source).controller)
}

pub static CARD: CardDef = CardDef {
    start_your_engines: true,
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        pump_for_each_first_or_double_striker,
        "Whenever Tsagan attacks, creatures you control get +1/+0 until end of turn for each creature you control with first strike or double strike.",
    )],
    statics: &[
        static_ability(Layer::Ability, itself_at_max_speed, statics::have_deathtouch, "Max speed \u{2014} Tsagan has deathtouch."),
        static_ability(
            Layer::Ability,
            other_creatures_you_control_at_max_speed,
            statics::have_first_strike,
            "Max speed \u{2014} other creatures you control have first strike.",
        ),
    ],
    ..oracle::TSAGAN_RAIDER_WARLORD
};
