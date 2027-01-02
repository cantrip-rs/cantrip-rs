use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::plus_pt;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Unattach Elbrus, then transform it." (CR 701.3d, 701.27a): it transforms whether or not it could be unattached (its
/// ruling). An Elbrus that has left the battlefield does neither (CR 400.7), and one that has already transformed since the
/// ability was put on the stack does not transform again (CR 701.27g).
fn unattach_then_transform(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.unattach(item.object);
    g.end_sentence();
    g.transform_by(item.object, item)
}

/// "Whenever a player loses the game" (CR 104.3, 603.2): any player, however they lose.
fn a_player_loses_the_game(_: &dyn Query, _: ObjectId, event: &Event) -> Option<Fired> {
    matches!(event, Event::GameLost { .. }).then_some(()).and(Fired::PLAIN)
}

/// Withengar Unbound: flying, intimidate and trample are core keywords.
pub static BACK: CardDef = CardDef {
    abilities: &[triggered(
        when(EventMask::GAME_OVER, a_player_loses_the_game),
        effects::counters_on_self::<{ CounterKind::PlusOne as usize }, 13>,
        "Whenever a player loses the game, put thirteen +1/+1 counters on Withengar Unbound.",
    )],
    ..oracle::WITHENGAR_UNBOUND
};

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::PtModify, attached_object, plus_pt::<1, 0>, "Equipped creature gets +1/+0.")],
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER,
            unattach_then_transform,
            "When equipped creature deals combat damage to a player, unattach Elbrus, then transform it.",
        ),
        equip(mana("{1}"), "Equip {1}"),
    ],
    back: Some(&BACK),
    ..oracle::ELBRUS_THE_BINDING_BLADE
};
