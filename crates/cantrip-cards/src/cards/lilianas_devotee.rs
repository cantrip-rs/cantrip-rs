use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_of_subtype};
use cantrip_mechanics::{history, lands, tokens, triggers};
use cantrip_oracle as oracle;

static MAKE_A_ZOMBIE: Question =
    Question::new("CreateToken", "pay {cost} to create a 2/2 black Zombie creature token?", "A 2/2 black Zombie creature token", "Pay {cost}", "Don't");

/// "You may pay {1}{B}. If you do, create a 2/2 black Zombie creature token." (CR 118.12): once, whatever was paid before.
fn pay_to_create_a_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost("{1}{B}"), &MAKE_A_ZOMBIE)? {
        tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, your_of_subtype::<{ lands::sub(Subtype::Zombie) }>, plus_pt::<1, 0>, "Zombies you control get +1/+0.")],
    // "At the beginning of your end step, if a creature died this turn" (CR 603.4).
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        pay_to_create_a_zombie,
        "At the beginning of your end step, if a creature died this turn, you may pay {1}{B}. If you do, create a 2/2 black Zombie creature token.",
    )
    .condition(history::a_creature_died_this_turn)],
    ..oracle::LILIANAS_DEVOTEE
};

/// The Zombie token it makes.
pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
