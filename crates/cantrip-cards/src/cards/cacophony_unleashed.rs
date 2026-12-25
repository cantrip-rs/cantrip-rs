use cantrip_api::*;
use cantrip_mechanics::effects::{self, becomes_creature_in_addition, CreatureForm};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

const LEGENDARY: Supertypes = Supertypes { basic: false, legendary: true, snow: false, world: false };

/// "Destroy all nonenchantment creatures" (CR 701.8a): judged as the ability resolves, so this enchantment, become a creature, is spared.
fn destroy_all_nonenchantment_creatures(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let mut creatures = effects::creatures_on_the_battlefield(g);
    creatures.retain(|&id| !g.chars(id).is(CardType::Enchantment));
    g.destroy_all(&creatures);
    Ok(())
}

/// "Until end of turn, this enchantment becomes a legendary 6/6 Nightmare God creature with menace and deathtouch. It's still an
/// enchantment." (CR 205.1b, 205.4a): one instruction (CR 608.2c), the supertype added with the rest.
fn becomes_a_legendary_6_6_nightmare_god(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    const GOD: CreatureForm = CreatureForm::new(6, 6, &[Subtype::Nightmare, Subtype::God]).with(&[Keyword::Menace, Keyword::Deathtouch]);
    g.one_instruction(&mut |g| {
        g.add_effect(item.object, item.object, EffectKind::AddSupertypes(LEGENDARY), Duration::EndOfTurn);
        becomes_creature_in_addition(g, item, &GOD, Duration::EndOfTurn)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            destroy_all_nonenchantment_creatures,
            "When this enchantment enters, if you cast it, destroy all nonenchantment creatures.",
        )
        .condition(triggers::if_you_cast_it),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_types_you_control_enters::<{ triggers::types::ENCHANTMENT }>),
            becomes_a_legendary_6_6_nightmare_god,
            "Whenever this enchantment or another enchantment you control enters, until end of turn, this enchantment becomes a legendary 6/6 Nightmare God creature with menace and deathtouch. It's still an enchantment.",
        ),
    ],
    ..oracle::CACOPHONY_UNLEASHED
};
