use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a 2/1 white and black Inkling creature token with flying" (CR 111.1, 111.4): `tokens::INKLING_2_1` is that token.
fn create_an_inkling_with_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::INKLING_2_1, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "{T}, Sacrifice a creature" (CR 602.2b, 701.21a): the creature sacrificed is a creature you control.
        ability(
            TAP.and(sacrifice(1, targets::filters::creature)),
            effects::two_plus_one_counters_on_target,
            "{T}, Sacrifice a creature: Put two +1/+1 counters on target creature.",
        )
        .targets(&[targets::CREATURE]),
        // "Remove a counter from a creature you control" (CR 118.3, 122.1): a counter of any kind.
        ability(
            TAP.and(remove_counters_among(1, targets::filters::creature)),
            tokens::create_a_treasure,
            "{T}, Remove a counter from a creature you control: Create a Treasure token.",
        ),
        ability(
            TAP.and(sacrifice(1, targets::filters::artifact)),
            create_an_inkling_with_flying,
            "{T}, Sacrifice an artifact: Create a 2/1 white and black Inkling creature token with flying.",
        ),
        // "{3}{B}: Untap Fain" (CR 701.26b): the untap is of this creature, the source of the ability.
        ability(cost("{3}{B}"), effects::untap_self, "{3}{B}: Untap Fain."),
    ],
    ..oracle::FAIN_THE_BROKER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE, &tokens::INKLING_2_1];
