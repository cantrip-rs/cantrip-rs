use cantrip_api::*;
use cantrip_mechanics::select::{ANY_NUMBER, CREATURE_OR_LAND};
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "−10: Look at the top ten cards of your library. You may put any number of creature and/or land cards from among them onto the
/// battlefield. Put the rest on the bottom of your library in a random order." (CR 701.20e, 110.2a): they enter together (the ruling).
fn minus_ten(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = Selection::of(ANY_NUMBER, &[CREATURE_OR_LAND]).called("creature or land");
    library::look_at_top_onto_battlefield_select(g, item.controller, item.object, 10, rule, false, library::Rest::BottomRandom)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(2), effects::untap_targets, "+2: Untap up to two target creatures and up to two target lands.")
            .targets(&[targets::CREATURE.between(0, 2), targets::LAND.between(0, 2)]),
        ability(loyalty(-3), effects::target_creature_gets::<5, 5>, "\u{2212}3: Target creature gets +5/+5 until end of turn.").targets(&[targets::CREATURE]),
        ability(
            loyalty(-10),
            minus_ten,
            "\u{2212}10: Look at the top ten cards of your library. You may put any number of creature and/or land cards from among them onto the battlefield. Put the rest on the bottom of your library in a random order.",
        ),
    ],
    ..oracle::NISSA_GENESIS_MAGE
};
