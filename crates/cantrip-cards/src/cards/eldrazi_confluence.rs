use cantrip_api::*;
use cantrip_mechanics::{effects, exile_first_target_then_return_tapped, targets, tokens};
use cantrip_oracle as oracle;

/// "Choose three. You may choose the same mode more than once." (CR 700.2d): three modes, a mode may repeat, each chosen as the
/// spell is cast (CR 601.2b) and carried out in the order printed as it resolves (CR 608.2c).
static MODAL: ModalDef = modes(&[
    mode(effects::target_creature_gets::<3, -3>, "Target creature gets +3/-3 until end of turn.").targets(&[targets::CREATURE]),
    mode(exile_first_target_then_return_tapped, "Exile target nonland permanent, then return it to the battlefield tapped under its owner's control.")
        .targets(&[targets::NONLAND_PERMANENT]),
    mode(tokens::create_eldrazi_scions::<1>, "Create a 1/1 colorless Eldrazi Scion creature token with \"Sacrifice this token: Add {C}.\""),
])
    .choose(3, 3)
    .repeat();

pub static EXTRA: &[&CardDef] = &[&tokens::ELDRAZI_SCION];

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::ELDRAZI_CONFLUENCE };
