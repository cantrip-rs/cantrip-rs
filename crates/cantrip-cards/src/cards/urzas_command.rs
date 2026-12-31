use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "Create a tapped 0/0 colorless Construct artifact creature token with 'This token gets +1/+1 for each artifact you control.'"
/// (CR 111.1, 111.4): one `CONSTRUCT` under the spell's controller, made tapped; its +1/+1 is the token's own static ability.
fn create_a_tapped_construct(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::CONSTRUCT, 1).map(drop)
}

/// "Choose two —" (CR 700.2, 700.2d): exactly two different modes, none of them targeted, carried out in the order printed (CR 608.2c).
/// The first mode's "creatures you don't control" are the creatures each opponent controls (no teams in this game), and no creature
/// that enters later is affected (CR 611.2c). "Create a tapped Powerstone token." is CR 111.10h.
static MODAL: ModalDef = modes(&[
    mode(effects::creatures_your_opponents_control_get::<-2, 0>, "Creatures you don't control get -2/-0 until end of turn."),
    mode(|g, item| tokens::create_tapped_powerstone(g, item.controller),"Create a tapped Powerstone token."),
    mode(create_a_tapped_construct, "Create a tapped 0/0 colorless Construct artifact creature token with \"This token gets +1/+1 for each artifact you control.\""),
    mode(effects::scry_then_draw::<1>, "Scry 1, then draw a card."),
])
.choose(2, 2);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::URZAS_COMMAND };

pub static EXTRA: &[&CardDef] = &[&tokens::POWERSTONE, &tokens::CONSTRUCT];
