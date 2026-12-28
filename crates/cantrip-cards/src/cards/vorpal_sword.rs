use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::statics::{have_deathtouch, plus_pt};
use cantrip_mechanics::triggers::EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Until end of turn, this Equipment gains ..." (CR 611.2a, 613.1f): the ability is the Equipment's own, wherever it is then
/// attached. It is this card's, whatever object is resolving it (a copy of the Sword gains it too).
fn gain_the_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = g.card_id(&CARD);
    g.add_effect(item.object, item.object, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{5}{B}{B}{B}"),
            gain_the_ability,
            "{5}{B}{B}{B}: Until end of turn, this Equipment gains \"Whenever equipped creature deals combat damage to a player, that player loses the game.\"",
        ),
        equip(mana("{B}{B}"), "Equip {B}{B}"),
    ],
    delayed: &[triggered(
        EQUIPPED_CREATURE_DEALS_COMBAT_DAMAGE_TO_PLAYER_EVENT,
        effects::that_player_loses_the_game,
        "Whenever equipped creature deals combat damage to a player, that player loses the game.",
    )],
    statics: &[
        static_ability(Layer::Ability, attached_object, have_deathtouch, "Equipped creature has deathtouch."),
        static_ability(Layer::PtModify, attached_object, plus_pt::<2, 0>, "Equipped creature gets +2/+0.").continues(),
    ],
    ..oracle::VORPAL_SWORD
};
