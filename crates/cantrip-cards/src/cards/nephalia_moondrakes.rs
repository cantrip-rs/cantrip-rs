use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature enters, target creature gains flying until end of turn" (CR 603.2, 611.2a).
        triggered(triggers::THIS_ENTERS, |g, item| effects::targets_gain(g, item, Keyword::Flying), "When this creature enters, target creature gains flying until end of turn.")
            .targets(&[targets::CREATURE]),
        // It functions only in its owner's graveyard, and its cost exiles it (CR 113.6m).
        ability(
            cost("{4}{U}{U}").and(EXILE_THIS),
            effects::creatures_you_control_gain_until_end_of_turn::<{ Keywords::of(&[Keyword::Flying]).0 }>,
            "{4}{U}{U}, Exile this card from your graveyard: Creatures you control gain flying until end of turn.",
        )
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::NEPHALIA_MOONDRAKES
};
