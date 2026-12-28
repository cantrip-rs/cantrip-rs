use cantrip_api::*;
use cantrip_mechanics::{effects::gain_control_untap_haste, targets, tokens};
use cantrip_oracle as oracle;

/// "Gain control of target creature until end of turn. Untap that creature. It gains haste until end of turn. Create a Blood
/// token." (CR 111.10, 613.1b, 611.2a): the Blood token is made even when the creature was already under its controller's
/// control; nothing at all if the target is no longer legal, and no Blood token either (CR 608.2b, the ruling on Blood tokens).
fn bloody_betrayal(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    gain_control_untap_haste(g, item);
    g.end_sentence();
    tokens::create_blood(g, item.controller)
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::CREATURE], bloody_betrayal), ..oracle::BLOODY_BETRAYAL };

pub static EXTRA: &[&CardDef] = &[&tokens::BLOOD];
