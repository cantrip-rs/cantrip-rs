use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::tokens;
use cantrip_mechanics::triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT;
use cantrip_oracle as oracle;

/// "Create two tapped 1/1 white Spirit creature tokens with flying. If that creature is legendary, instead create two of those
/// tokens that are tapped and attacking." (CR 614.1, 608.2h, 508.4): whether the attacker is legendary is asked as this
/// resolves (as it last was if it has left). Only the attacking player's tokens can be attacking, each attacking what its
/// controller chooses; another player's two are tapped (CR 508.4).
fn two_spirits(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(attacker) = item.subject else { return Ok(()) };
    if g.chars(attacker).supertypes.legendary && g.state().turn.active == item.controller {
        let spirit = g.card_id(&tokens::WHITE_FLYING_SPIRIT);
        create_attacking_of_your_choice(g, item.controller, item.object, spirit, 2, true)?;
    } else {
        tokens::create_tapped(g, item.controller, &tokens::WHITE_FLYING_SPIRIT, 2)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            ATTACHED_CREATURE_ATTACKS_SUBJECT,
            two_spirits,
            "Whenever equipped creature attacks, create two tapped 1/1 white Spirit creature tokens with flying. If that creature is legendary, instead create two of those tokens that are tapped and attacking.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<3, 1>, "Equipped creature gets +3/+1.")],
    ..oracle::AND_RIL_FLAME_OF_THE_WEST
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
