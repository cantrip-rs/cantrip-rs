use cantrip_api::*;
use cantrip_mechanics::{behold, tokens, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice a Spirit: Add {R}." is a mana ability (CR 605.1a), usable while a spell is being paid for: any Spirit permanent you
/// control may be sacrificed.
pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(sacrifice(1, behold::spirit), add_n(Mana::R, 1), "Sacrifice a Spirit: Add {R}."),
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            tokens::create_a_white_flying_spirit,
            "Whenever you cast a noncreature spell, create a 1/1 white Spirit creature token with flying.",
        ),
    ],
    ..oracle::KYKAR_WINDS_FURY
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
