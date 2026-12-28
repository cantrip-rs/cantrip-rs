use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{protection, statics, triggers};
use cantrip_oracle as oracle;

/// "Equipped creature ... has protection from red and from white." (CR 702.16, layer 6): the first part of the one effect the
/// +2/+2 continues (CR 613.6).
fn protection_from_red_and_white(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    protection::from_color::<{ Color::Red as u8 }>(view, source, chars);
    protection::from_color::<{ Color::White as u8 }>(view, source, chars);
}

/// "This Equipment deals damage to that player equal to the number of cards in their hand and you gain 1 life for each card in
/// your hand." (CR 120.3, 119.3, 608.2h): both hands are counted as the ability resolves, before either happens, and it is one
/// instruction; the damage's source is the Equipment (as it last was if it has left, CR 113.7a). The life is gained whatever
/// becomes of the damage.
fn damage_and_gain_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Player(player) = item.subject else { return Ok(()) };
    let theirs = g.state().zone(Zone::hand(player)).len() as u32;
    let yours = g.state().zone(Zone::hand(item.controller)).len() as i32;
    instruction(g, |g| {
        g.damage(item.object, Target::Player(player), theirs);
        g.gain_life(item.controller, yours);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            damage_and_gain_life,
            "Whenever equipped creature deals combat damage to a player, this Equipment deals damage to that player equal to the number of cards in their hand and you gain 1 life for each card in your hand.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, protection_from_red_and_white, "Equipped creature has protection from red and from white."),
        static_ability(Layer::PtModify, attached_object, statics::plus_pt::<2, 2>, "Equipped creature gets +2/+2.").continues(),
    ],
    ..oracle::SWORD_OF_WAR_AND_PEACE
};
