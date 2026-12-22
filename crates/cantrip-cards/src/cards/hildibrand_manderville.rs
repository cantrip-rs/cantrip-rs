use cantrip_api::*;
use cantrip_mechanics::statics::{plus_pt, your_creature_tokens};
use cantrip_mechanics::{effects, tokens, triggers::THIS_DIES};
use cantrip_oracle as oracle;

/// The Adventure, Gentleman's Rise: "Create a 2/2 black Zombie creature token."
fn create_zombie(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ZOMBIE, 1)?;
    Ok(())
}

pub static GENTLEMANS_RISE: CardDef = CardDef {
    spell: spell(&[], create_zombie),
    ..oracle::GENTLEMANS_RISE
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, your_creature_tokens, plus_pt::<1, 1>, "Creature tokens you control get +1/+1.")],
    abilities: &[triggered(
        THIS_DIES,
        effects::may_cast_this_from_your_graveyard_as_an_adventure,
        "When Hildibrand Manderville dies, you may cast it from your graveyard as an Adventure until the end of your next turn.",
    )],
    adventure: Some(&GENTLEMANS_RISE),
    ..oracle::HILDIBRAND_MANDERVILLE
};

pub static EXTRA: &[&CardDef] = &[&GENTLEMANS_RISE, &tokens::ZOMBIE];
