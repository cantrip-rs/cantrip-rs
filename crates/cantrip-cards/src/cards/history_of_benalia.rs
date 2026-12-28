use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "III \u{2014} Knights you control get +2/+1 until end of turn." (CR 611.2c): `effects::subtype_you_control_get` over Knight. The
/// Knights are the ones the controller has as the chapter resolves, so a Knight that enters later is not pumped.
fn knights_get_plus_two_plus_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::subtype_you_control_get(g, item, Subtype::Knight, 2, 1);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, tokens::create_a_knight, "I \u{2014} Create a 2/2 white Knight creature token with vigilance."),
        chapter(2, tokens::create_a_knight, "II \u{2014} Create a 2/2 white Knight creature token with vigilance."),
        chapter(3, knights_get_plus_two_plus_one, "III \u{2014} Knights you control get +2/+1 until end of turn."),
    ],
    ..oracle::HISTORY_OF_BENALIA
};

pub static EXTRA: &[&CardDef] = &[&tokens::KNIGHT];
