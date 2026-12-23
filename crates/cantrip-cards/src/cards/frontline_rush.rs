use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

static MODAL: ModalDef = modes(&[
    mode(tokens::create_goblins::<2>, "Create two 1/1 red Goblin creature tokens."),
    mode(effects::target_creature_gets_plus_x_x_for_creatures_you_control, "Target creature gets +X/+X until end of turn, where X is the number of creatures you control.")
        .targets(&[targets::CREATURE]),
])
.choose(1, 1);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::FRONTLINE_RUSH };

pub static EXTRA: &[&CardDef] = &[&tokens::GOBLIN];
