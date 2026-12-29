use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create two tapped 1/1 white Spirit creature tokens with flying." (CR 111.1, 111.4): both made together, tapped.
fn two_tapped_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 2).map(|_| ())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], two_tapped_spirits), ..oracle::SHADOW_SUMMONING };

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
