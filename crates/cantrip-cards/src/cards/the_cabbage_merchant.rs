use cantrip_api::*;
use cantrip_mechanics::{lands, sacrifice_one_of, tokens, triggers, untapped_subtype_you_control};
use cantrip_oracle as oracle;

/// "Sacrifice a Food token" (CR 701.21a, 111.1): one token of your choice with the Food subtype; a Food that is a card is not one.
fn sacrifice_a_food_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut eligible = g.permanents_of(item.controller);
    eligible.retain(|&id| g.obj(id).token && g.chars(id).has_subtype(Subtype::Food));
    sacrifice_one_of(g, item.controller, item.object, 1, eligible)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // "Whenever an opponent casts a noncreature spell, create a Food token" (CR 603.2, 601.2i, 111.10b): the spell is judged as
        // it stands on the stack, and the trigger is about the player who cast it (Kambal and Cindervines print it too).
        triggered(
            when_asked(EventMask::SPELL_CAST, triggers::an_opponent_casts_a_noncreature_spell),
            tokens::create_a_food_token,
            "Whenever an opponent casts a noncreature spell, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
        ),
        // "Whenever a creature deals combat damage to you, sacrifice a Food token" (CR 510.2): once for each creature that does.
        triggered(
            triggers::CREATURE_DEALS_COMBAT_DAMAGE_TO_YOU,
            sacrifice_a_food_token,
            "Whenever a creature deals combat damage to you, sacrifice a Food token.",
        ),
        // "Tap two untapped Foods you control: Add one mana of any color" (CR 605.1a, 118.3): a mana ability whose cost taps two
        // untapped Foods you choose. The Foods are not this permanent, so the summoning sickness rule (CR 302.6) does not apply.
        mana_ability(
            Cost::tap_untapped(2, untapped_subtype_you_control::<{ lands::sub(Subtype::Food) }>),
            add_any_color(1),
            "Tap two untapped Foods you control: Add one mana of any color.",
        ),
    ],
    ..oracle::THE_CABBAGE_MERCHANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
