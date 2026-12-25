use cantrip_api::*;
use cantrip_mechanics::statics::card_type_cards_in_your_graveyard;
use cantrip_oracle as oracle;

/// "This creature's power and toughness are each equal to the number of creature cards in your graveyard." (CR 613.4b): counted
/// again whenever characteristics are computed. An ability an object gives itself is not characteristic-defining (CR 604.3a), so it
/// applies in layer 7b, at the timestamp of the effect that gave it (CR 613.7a).
fn power_and_toughness_are_creature_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let count = card_type_cards_in_your_graveyard(q, source, CardType::Creature) as i32;
    chars.power = Some(count);
    chars.toughness = Some(count);
}

/// "Until end of turn, this land becomes a black and green Plant Zombie creature with '...' It's still a land." (CR 205.1b, 613.1d-f):
/// it sets no power and toughness itself; the ability it gives does. The colors and creature types are words of this card's text
/// (CR 612).
fn becomes_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let me = item.object;
    let words = g.words(me);
    let colors = words.colors(ColorSet(ColorSet::of(Color::Black).0 | ColorSet::of(Color::Green).0));
    let sized = AbilityRef::delayed(item.ability.card, 0);
    instruction(g, |g| {
        g.add_effect(me, me, EffectKind::AddTypes(TypeSet::of(&[CardType::Creature])), Duration::EndOfTurn);
        g.add_effect(me, me, EffectKind::AddSubtype(words.subtype(Subtype::Plant)), Duration::EndOfTurn);
        g.add_effect(me, me, EffectKind::AddSubtype(words.subtype(Subtype::Zombie)), Duration::EndOfTurn);
        g.add_effect(me, me, EffectKind::SetColors(colors), Duration::EndOfTurn);
        g.add_effect(me, me, EffectKind::AddAbility(sized), Duration::EndOfTurn);
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add(Mana::C), "{T}: Add {C}."),
        ability(cost("{3}{B}{G}"), becomes_creature, "{3}{B}{G}: Until end of turn, this land becomes a black and green Plant Zombie creature with \"This creature's power and toughness are each equal to the number of creature cards in your graveyard.\" It's still a land."),
    ],
    delayed: &[granted_static(
        Layer::PtSet,
        power_and_toughness_are_creature_cards_in_your_graveyard,
        "This creature's power and toughness are each equal to the number of creature cards in your graveyard.",
    )],
    ..oracle::SVOGTHOS_THE_RESTLESS_TOMB
};
