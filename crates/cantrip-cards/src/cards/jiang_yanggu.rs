use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, tokens};
use cantrip_oracle as oracle;

/// "If you don't control a creature named Mowu, create Mowu, ..." (CR 608.2h): asked as the ability resolves; a creature of that name
/// an opponent controls doesn't count.
fn create_mowu(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you_have_one = g.permanents_of(item.controller).into_iter().any(|id| g.chars(id).is(CardType::Creature) && library::object_names(g, id).contains(&"Mowu"));
    if !you_have_one {
        tokens::create(g, item.controller, &tokens::MOWU, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::target_creature_gets::<2, 2>, "+1: Target creature gets +2/+2 until end of turn.").targets(&[targets::CREATURE]),
        ability(loyalty(-1), create_mowu, "\u{2212}1: If you don't control a creature named Mowu, create Mowu, a legendary 3/3 green Dog creature token."),
        ability(
            loyalty(-5),
            effects::first_target_gains_trample_and_grows_by_your_lands,
            "\u{2212}5: Until end of turn, target creature gains trample and gets +X/+X, where X is the number of lands you control.",
        )
        .targets(&[targets::CREATURE]),
    ],
    ..oracle::JIANG_YANGGU
};

pub static EXTRA: &[&CardDef] = &[&tokens::MOWU];
