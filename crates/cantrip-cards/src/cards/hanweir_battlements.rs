use cantrip_api::*;
use cantrip_mechanics::{combat, effects, meld, targets, tokens, triggers};
use cantrip_oracle as oracle;

const GARRISON: &str = "Hanweir Garrison";

/// "If you both own and control this land and a creature named Hanweir Garrison, exile them, then meld them into Hanweir, the
/// Writhing Township." (CR 701.42a, 713.1a, 608.2c): asked only as the ability resolves.
fn meld_with_the_garrison(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    meld::if_both_exile_then_meld(g, item, CardType::Creature, GARRISON)
}

/// "Create two 3/2 colorless Eldrazi Horror creature tokens that are tapped and attacking." (CR 508.4): created together, their
/// controller choosing what each one attacks.
fn two_attacking_horrors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let horror = g.card_id(&tokens::ELDRAZI_HORROR);
    combat::create_attacking_of_your_choice(g, item.controller, item.object, horror, 2, true)?;
    Ok(())
}

/// The meld card of Hanweir Battlements and Hanweir Garrison (CR 713.1a): a combined back face, which has no characteristics
/// outside the melded permanent (CR 713.1b). Trample and haste are core keywords.
pub static WRITHING_TOWNSHIP: CardDef = CardDef {
    abilities: &[triggered(triggers::THIS_ATTACKS, two_attacking_horrors, "Whenever Hanweir attacks, create two 3/2 colorless Eldrazi Horror creature tokens that are tapped and attacking.")],
    ..oracle::HANWEIR_THE_WRITHING_TOWNSHIP
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{R}, {T}"),
            effects::first_target_gains_until_end_of_turn::<{ Keywords::of(&[Keyword::Haste]).0 }>,
            "{R}, {T}: Target creature gains haste until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(
            cost("{3}{R}{R}, {T}"),
            meld_with_the_garrison,
            "{3}{R}{R}, {T}: If you both own and control this land and a creature named Hanweir Garrison, exile them, then meld them into Hanweir, the Writhing Township.",
        ),
    ],
    meld: Some(Meld { with: GARRISON, into: &WRITHING_TOWNSHIP }),
    ..oracle::HANWEIR_BATTLEMENTS
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_HORROR];
