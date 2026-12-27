use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Kor Ally creature token that's tapped and attacking" (CR 111.1, 508.4): the token's controller chooses which
/// player, planeswalker or battle it attacks, which need not be what the equipped creature attacks. It is made even if the Equipment
/// or the creature is gone by now, as long as there is still something to attack.
fn kor_ally_tapped_and_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let kor = g.card_id(&tokens::KOR_ALLY_1_1_WHITE);
    create_attacking_of_your_choice(g, item.controller, item.object, kor, 1, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EQUIPPED_CREATURE_ATTACKS, kor_ally_tapped_and_attacking, "Whenever equipped creature attacks, create a 1/1 white Kor Ally creature token that's tapped and attacking."),
        equip(mana("{1}"), "Equip {1}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0.")],
    ..oracle::CAPTAINS_CLAWS
};

pub static EXTRA: &[&CardDef] = &[&tokens::KOR_ALLY_1_1_WHITE];
