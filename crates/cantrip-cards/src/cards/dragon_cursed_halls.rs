use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER};
use cantrip_oracle as oracle;

/// "Until end of turn, target creature gains 'Whenever this creature deals combat damage to a player, create a Treasure token.'"
/// (CR 611.2a, 613.1f): the ability is the creature's own, so its controller creates the token, whoever activated the Halls.
fn grant_treasure(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Some(creature) = targets::object(g, item, 0) {
        let this = g.card_id(&CARD);
        g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(
            cost("{1}, {T}"),
            grant_treasure,
            "{1}, {T}: Until end of turn, target creature gains \"Whenever this creature deals combat damage to a player, create a Treasure token.\"",
        )
        .targets(&[targets::CREATURE]),
    ],
    delayed: &[triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER,
        tokens::create_a_treasure,
        "Whenever this creature deals combat damage to a player, create a Treasure token.",
    )],
    ..oracle::DRAGON_CURSED_HALLS
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
