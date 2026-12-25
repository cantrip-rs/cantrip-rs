use cantrip_api::*;
use cantrip_mechanics::{fight, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// The nightbound face, Tovolar's Packleader: "Whenever this creature enters or attacks, create two 2/2 green Wolf creature tokens."
/// (CR 603.2, 508.1) and "{2}{G}{G}: Another target Wolf or Werewolf you control fights target creature you don't control." (CR
/// 701.14a, 115.1): the first target fights the second as the ability resolves. Nightbound and the characteristics come from the JSON.
pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            tokens::create_two_wolves,
            "Whenever this creature enters or attacks, create two 2/2 green Wolf creature tokens.",
        ),
        ability(
            cost("{2}{G}{G}"),
            fight::first_target_fights_second,
            "{2}{G}{G}: Another target Wolf or Werewolf you control fights target creature you don't control.",
        )
        .targets(&[targets::ANOTHER_WOLF_OR_WEREWOLF_YOU_CONTROL, targets::CREATURE_YOU_DONT_CONTROL]),
    ],
    ..oracle::TOVOLARS_PACKLEADER
};

/// The daybound face, Tovolar's Huntmaster: "When this creature enters, create two 2/2 green Wolf creature tokens." (CR 603.2, 603.6a).
/// Daybound and the 6/6 characteristics come from the card's JSON; the back face is `BACK`.
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tokens::create_two_wolves,
        "When this creature enters, create two 2/2 green Wolf creature tokens.",
    )],
    back: Some(&BACK),
    ..oracle::TOVOLARS_HUNTMASTER
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
