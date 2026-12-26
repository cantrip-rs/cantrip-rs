use cantrip_api::*;
use cantrip_mechanics::{effects, triggers::noncreature_spell_you_cast};
use cantrip_oracle as oracle;

/// "This creature's power and toughness are each equal to the number of lore counters on it." (CR 613.4a, 122.1): the lore
/// counters on the object itself, re-asked in layer 7b on every pass.
fn power_and_toughness_are_lore_counters(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let lore = q.state().obj(source).counters(CounterKind::Lore) as i32;
    chars.power = Some(lore);
    chars.toughness = Some(lore);
}

/// "{W}: Until end of turn, this enchantment becomes a Monk Avatar creature in addition to its other types and gains 'This
/// creature's power and toughness are each equal to the number of lore counters on it.'" (CR 205.1b, 613.1d, 613.1f, 611.2a):
/// the types and the granted ability last until the end of the turn, on this object only (CR 400.7). The Monk and Avatar
/// types are read through the words of this card's text (CR 612).
fn become_a_monk_avatar_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let monk = g.words(item.object).subtype(Subtype::Monk);
    let avatar = g.words(item.object).subtype(Subtype::Avatar);
    let me = g.card_id(&CARD);
    instruction(g, |g| {
        g.add_effect(item.object, item.object, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::EndOfTurn);
        g.add_effect(item.object, item.object, EffectKind::AddSubtype(monk), Duration::EndOfTurn);
        g.add_effect(item.object, item.object, EffectKind::AddSubtype(avatar), Duration::EndOfTurn);
        g.add_effect(item.object, item.object, EffectKind::AddAbility(AbilityRef::delayed(me, 0)), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, noncreature_spell_you_cast),
            effects::counters_on_self::<{ CounterKind::Lore as usize }, 1>,
            "Whenever you cast a noncreature spell, put a lore counter on this enchantment.",
        ),
        ability(cost("{2}{W}"), effects::counters_on_self::<{ CounterKind::Lore as usize }, 1>, "{2}{W}: Put a lore counter on this enchantment."),
        ability(
            cost("{W}"),
            become_a_monk_avatar_until_end_of_turn,
            "{W}: Until end of turn, this enchantment becomes a Monk Avatar creature in addition to its other types and gains \"This creature's power and toughness are each equal to the number of lore counters on it.\"",
        ),
    ],
    delayed: &[granted_static(
        Layer::PtSet,
        power_and_toughness_are_lore_counters,
        "This creature's power and toughness are each equal to the number of lore counters on it.",
    )],
    ..oracle::MYTH_REALIZED
};
