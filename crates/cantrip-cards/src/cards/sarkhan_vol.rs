use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create five 4/4 red Dragon creature tokens with flying." (CR 111.1)
fn five_dragons(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DRAGON_4_4, 5)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            loyalty(1),
            effects::creatures_you_control_get_and_gain::<1, 1, { Keywords::of(&[Keyword::Haste]).0 }>,
            "+1: Creatures you control get +1/+1 and gain haste until end of turn.",
        ),
        ability(
            loyalty(-2),
            effects::gain_control_untap_haste_until_end_of_turn,
            "\u{2212}2: Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn.",
        )
        .targets(&[targets::CREATURE]),
        ability(loyalty(-6), five_dragons, "\u{2212}6: Create five 4/4 red Dragon creature tokens with flying."),
    ],
    ..oracle::SARKHAN_VOL
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_4_4];
