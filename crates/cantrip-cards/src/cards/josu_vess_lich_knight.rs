use cantrip_api::*;
use cantrip_mechanics::{kicker, tokens, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE_KNIGHT];

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{5}{B}")),
    abilities: &[triggered(THIS_ENTERS, create_eight_zombie_knights, "When Josu Vess enters, if he was kicked, create eight 2/2 black Zombie Knight creature tokens with menace.")
        .condition(kicker::was_kicked)],
    ..oracle::JOSU_VESS_LICH_KNIGHT
};

fn create_eight_zombie_knights(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ZOMBIE_KNIGHT, 8)?;
    Ok(())
}
