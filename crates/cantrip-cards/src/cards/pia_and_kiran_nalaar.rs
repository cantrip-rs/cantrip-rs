use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When Pia and Kiran Nalaar enters, create two 1/1 colorless Thopter artifact creature tokens with flying." (CR 111.1, 603.6a).
fn create_two_thopters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::THOPTER, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            create_two_thopters,
            "When Pia and Kiran Nalaar enters, create two 1/1 colorless Thopter artifact creature tokens with flying.",
        ),
        ability(
            cost("{2}{R}").and(sacrifice(1, targets::filters::artifact)),
            effects::damage_first_target::<2>,
            "{2}{R}, Sacrifice an artifact: Pia and Kiran Nalaar deals 2 damage to any target.",
        )
        .targets(&[targets::ANY]),
    ],
    ..oracle::PIA_AND_KIRAN_NALAAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::THOPTER];
