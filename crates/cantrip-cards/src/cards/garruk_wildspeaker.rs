use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "+1: Untap two target lands." takes exactly two lands (CR 601.2c, 602.2b), any player's. "−4: Creatures you control get +3/+3 and
/// gain trample until end of turn." is one instruction on the creatures you control as it resolves (CR 611.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::untap_targets, "+1: Untap two target lands.").targets(&[targets::LAND.between(2, 2)]),
        ability(loyalty(-1), tokens::create_a_3_3_beast, "\u{2212}1: Create a 3/3 green Beast creature token."),
        ability(
            loyalty(-4),
            effects::creatures_you_control_get_and_gain::<3, 3, { Keywords::of(&[Keyword::Trample]).0 }>,
            "\u{2212}4: Creatures you control get +3/+3 and gain trample until end of turn.",
        ),
    ],
    ..oracle::GARRUK_WILDSPEAKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::BEAST_3_3];
