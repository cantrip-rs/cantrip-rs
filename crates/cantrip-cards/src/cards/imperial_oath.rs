use cantrip_api::*;
use cantrip_mechanics::{effects, tokens::{self, SAMURAI}};
use cantrip_oracle as oracle;

/// "Create three 2/2 white Samurai creature tokens with vigilance. Scry 3." The three tokens are made together from the shared
/// SAMURAI token (CR 701.7a), then the scry 3 looks at the top three cards of the library (CR 701.22a).
fn three_samurai_and_scry_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SAMURAI, 3)?;
    effects::scry(g, item, 3)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], three_samurai_and_scry_three),
    ..oracle::IMPERIAL_OATH
};

pub static EXTRA: &[&CardDef] = &[&SAMURAI];
