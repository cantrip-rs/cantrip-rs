use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{protection, statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature ... has protection from green and from blue." (CR 702.16, layer 6): the first part of the one effect the
/// +2/+2 continues (CR 613.6).
fn protection_from_green_and_blue(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Green as u8 }>(view, source, chars);
    protection::from_color::<{ Color::Blue as u8 }>(view, source, chars);
}

/// "You create a 2/2 green Wolf creature token and that player mills ten cards." (CR 111.1, 701.17a, 608.2c): the token first,
/// then the damaged player (the trigger's subject) mills; a library of fewer puts them all there (CR 701.17b).
fn wolf_and_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_wolf(g, item)?;
    if let Target::Player(player) = item.subject {
        g.mill(player, 10);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            wolf_and_mill,
            "Whenever equipped creature deals combat damage to a player, you create a 2/2 green Wolf creature token and that player mills ten cards.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, protection_from_green_and_blue, "Equipped creature has protection from green and from blue."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2.").continues(),
    ],
    ..oracle::SWORD_OF_BODY_AND_MIND
};

pub static EXTRA: &[&CardDef] = &[&tokens::WOLF];
