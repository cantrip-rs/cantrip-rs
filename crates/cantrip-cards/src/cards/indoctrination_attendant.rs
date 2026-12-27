use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this creature enters, you may return another permanent you control to its owner's hand. If you do, create a 1/1 colorless
/// Phyrexian Mite artifact creature token with toxic 1 and 'This token can't block.'" (CR 603.6a, 608.2d, 111.1). The token is made
/// only if a permanent was returned: `may_return_one_you_control_to_hand` says whether one was.
fn may_return_another_permanent_for_a_mite(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_return_one_you_control_to_hand(g, item, |_, id| id != item.object)? {
        tokens::create_phyrexian_mites::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        may_return_another_permanent_for_a_mite,
        "When this creature enters, you may return another permanent you control to its owner's hand. If you do, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\"",
    )],
    ..oracle::INDOCTRINATION_ATTENDANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::PHYREXIAN_MITE];
