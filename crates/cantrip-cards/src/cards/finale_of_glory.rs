use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// The 2/2 white Soldier creature token with vigilance (CR 111.4). Only this card makes it.
pub static SOLDIER_VIGILANCE: CardDef = CardDef { keywords: Keywords::of(&[Keyword::Vigilance]), text: "Vigilance", ..tokens::SOLDIER_2_2 };

/// "Create X 2/2 white Soldier creature tokens with vigilance. If X is 10 or more, also create X 4/4 white Angel creature
/// tokens with flying and vigilance." (CR 107.3a, 111.1): X as cast, the Soldiers first, then the Angels.
fn soldiers_and_angels(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SOLDIER_VIGILANCE, item.x)?;
    g.end_sentence();
    if item.x >= 10 {
        tokens::create(g, item.controller, &tokens::ANGEL, item.x)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], soldiers_and_angels), ..oracle::FINALE_OF_GLORY };

pub static EXTRA: &[&CardDef] = &[&SOLDIER_VIGILANCE, &tokens::ANGEL];
