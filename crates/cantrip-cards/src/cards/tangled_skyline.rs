use cantrip_api::*;
use cantrip_mechanics::{effects, lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this enchantment enters, you gain 5 life and incubate 5." The life is gained first, then the Incubator is made for
/// this enchantment's controller (CR 701.53a).
fn gain_five_and_incubate_five(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 5)?;
    tokens::incubate_n::<5>(g, item)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        gain_five_and_incubate_five,
        "When this enchantment enters, you gain 5 life and incubate 5.",
    )],
    statics: &[static_ability(
        Layer::Ability,
        statics::your_of_subtype::<{ lands::sub(Subtype::Phyrexian) }>,
        statics::have_reach,
        "Phyrexians you control have reach.",
    )],
    ..oracle::TANGLED_SKYLINE
};

pub static EXTRA: &[&CardDef] = &[&tokens::INCUBATOR, &tokens::PHYREXIAN];
