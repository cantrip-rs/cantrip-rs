use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, other_creatures_you_control, plus_pt};
use cantrip_mechanics::targets::{self, CREATURE_AN_OPPONENT_CONTROLS};
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Hunt for Heresy": "Tap target creature an opponent controls. Investigate." (CR 701.26a, 701.16a). The Clue is made only if
/// the target is still legal as it resolves: with its one target gone, the whole ability does nothing (CR 608.2b).
fn hunt_for_heresy(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(creature);
    tokens::investigate(g, item.controller)
}

/// "Unquestionable Wisdom": other creatures you control get +1/+0 and have vigilance (CR 613.1f, 613.4c). Vigilance is given
/// in layer 6 and the +1/+0 in layer 7c, by one ability to one set of creatures (CR 613.6).
pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(
            Layer::Ability,
            other_creatures_you_control,
            have_vigilance,
            "Unquestionable Wisdom — Other creatures you control get +1/+0 and have vigilance.",
        ),
        static_ability(
            Layer::PtModify,
            other_creatures_you_control,
            plus_pt::<1, 0>,
            "Unquestionable Wisdom — Other creatures you control get +1/+0 and have vigilance.",
        )
        .continues(),
    ],
    abilities: &[ability(
        cost("{1}, {T}"),
        hunt_for_heresy,
        "Hunt for Heresy — {1}, {T}: Tap target creature an opponent controls. Investigate.",
    )
    .targets(&[CREATURE_AN_OPPONENT_CONTROLS])],
    ..oracle::INQUISITOR_GREYFAX
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
