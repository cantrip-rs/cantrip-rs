use cantrip_api::*;
use cantrip_mechanics::effects::{of_subtype_you_control_gain_until_end_of_turn, return_this_card_to_battlefield};
use cantrip_mechanics::statics::{other_of_subtype_you_control, plus_pt};
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, Phyrexians you control gain menace until end of turn." The source is a Phyrexian too, so it
/// is among them (CR 611.2c).
/// "Other Phyrexians you control get +1/+1." (CR 613.4c)
/// "{3}{B}, Sacrifice an artifact or creature: Return this card from your graveyard to the battlefield. Activate only as a sorcery."
/// It functions only from the graveyard (CR 113.6b); the sacrifice is chosen as the cost is paid (CR 602.2b), and it is sorcery
/// speed (CR 602.5d).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            of_subtype_you_control_gain_until_end_of_turn::<{ lands::sub(Subtype::Phyrexian) }, { Keywords::of(&[Keyword::Menace]).0 }>,
            "When this creature enters, Phyrexians you control gain menace until end of turn.",
        ),
        ability(
            cost("{3}{B}").and(Cost::sacrifice(1, filters::artifact_or_creature)),
            return_this_card_to_battlefield,
            "{3}{B}, Sacrifice an artifact or creature: Return this card from your graveyard to the battlefield. Activate only as a sorcery.",
        )
        .sorcery_speed()
        .from(ZoneKind::Graveyard),
    ],
    statics: &[static_ability(
        Layer::PtModify,
        other_of_subtype_you_control::<{ lands::sub(Subtype::Phyrexian) }>,
        plus_pt::<1, 1>,
        "Other Phyrexians you control get +1/+1.",
    )],
    ..oracle::GRAFTED_BUTCHER
};
