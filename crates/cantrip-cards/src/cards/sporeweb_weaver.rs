use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature is dealt damage, you gain 1 life and create a 1/1 green Saproling creature token." (CR 120.3, CR 603.2).
/// The damage is any damage, spell or combat; the trigger goes on the stack once for each time it is dealt damage.
fn gain_1_life_and_create_a_saproling(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 1)?;
    tokens::create(g, item.controller, &tokens::SAPROLING, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Reach" is the only keyword here; "Hexproof from blue" (CR 702.11d) is `hexproof_from`, not plain hexproof (the parsed Oracle
    // line gives plain hexproof, which would stop the red Lightning Bolt too).
    keywords: Keywords::of(&[Keyword::Reach]),
    hexproof_from: HexproofFrom::color(Color::Blue),
    abilities: &[triggered(
        triggers::THIS_TAKES_DAMAGE,
        gain_1_life_and_create_a_saproling,
        "Whenever this creature is dealt damage, you gain 1 life and create a 1/1 green Saproling creature token.",
    )],
    ..oracle::SPOREWEB_WEAVER
};

pub static EXTRA: &[&CardDef] = &[&tokens::SAPROLING];
