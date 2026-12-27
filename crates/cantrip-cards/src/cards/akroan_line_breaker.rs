use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "This creature gets +2/+0 and gains intimidate until end of turn" (CR 611.2a, 702.13).
fn gets_plus_2_0_and_gains_intimidate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gets_and_gains(g, item, 2, 0, Keyword::Intimidate)
}

/// Heroic: "Whenever you cast a spell that targets this creature, this creature gets +2/+0 and gains intimidate until end of turn."
/// (CR 603.2, 601.2c).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::YOU_CAST_A_SPELL_THAT_TARGETS_THIS,
        gets_plus_2_0_and_gains_intimidate,
        "Heroic \u{2014} Whenever you cast a spell that targets this creature, this creature gets +2/+0 and gains intimidate until end of turn.",
    )],
    ..oracle::AKROAN_LINE_BREAKER
};
