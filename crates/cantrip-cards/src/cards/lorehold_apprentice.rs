use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::MAGECRAFT};
use cantrip_oracle as oracle;

/// The Spirit creatures you control as the ability resolves (CR 611.2c, 205.3m): permanents with the Spirit creature type that
/// are creatures (CR 205.2a), a noncreature Kindred with that type does not count.
fn your_spirit_creatures(g: &mut dyn Game, item: &StackItem) -> Vec<ObjectId> {
    let spirit = g.words(item.object).subtype(Subtype::Spirit);
    g.permanents_of(item.controller).into_iter().filter(|&id| g.chars(id).is(CardType::Creature) && g.chars(id).has_subtype(spirit)).collect()
}

/// "Until end of turn, Spirit creatures you control gain \"{T}: This creature deals 1 damage to each opponent.\"" (CR 611.2c,
/// 613.1f): each Spirit creature you control as the ability resolves is granted the card's delayed ability 0 (the tap ability
/// below), and no Spirit that enters later. The granted creature is the ability's source, so the damage is its own (CR 113.7),
/// and its {T} is subject to summoning sickness (CR 302.6).
fn spirits_gain_the_damage_ability(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let this = item.ability.card;
    let spirits = your_spirit_creatures(g, item);
    instruction(g, |g| {
        for spirit in spirits {
            g.add_effect(item.object, spirit, EffectKind::AddAbility(AbilityRef::delayed(this, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        MAGECRAFT,
        spirits_gain_the_damage_ability,
        "Magecraft \u{2014} Whenever you cast or copy an instant or sorcery spell, until end of turn, Spirit creatures you control gain \"{T}: This creature deals 1 damage to each opponent.\"",
    )],
    // The granted ability (the card's delayed ability 0): the creature it is on deals 1 damage to each opponent (CR 120.3).
    delayed: &[ability(TAP, effects::damage_each_opponent_n::<1>, "{T}: This creature deals 1 damage to each opponent.")],
    ..oracle::LOREHOLD_APPRENTICE
};
