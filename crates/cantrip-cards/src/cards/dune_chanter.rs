use cantrip_api::*;
use cantrip_mechanics::{chosen_type::your_permanent_spell_or_card, statics};
use cantrip_oracle as oracle;

/// "Lands you control and land cards you own that aren't on the battlefield" (CR 613.1d, 205.3i): a land on the battlefield is judged by
/// its controller, a land card in any other zone by its owner, since it has no controller there (CR 108.4).
fn lands_you_control_and_land_cards_you_own(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    so_far.is(CardType::Land) && your_permanent_spell_or_card(q, source, affected)
}

/// "Are Deserts in addition to their other types": the land type is added and the others stay (CR 305.7), the word "Desert" read
/// through this creature's own text (CR 612.2).
fn add_desert(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    chars.subtypes = chars.subtypes.with(q.words(source).subtype(Subtype::Desert));
}

/// "Mill two cards. You gain 1 life for each land card milled this way" (CR 701.17a): the land cards among those this mill moved, as they
/// are where they were put. With no land card among them no life is gained.
fn mill_two_gain_life_for_each_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let milled = g.mill(item.controller, 2);
    let lands = milled.iter().filter(|&&id| g.chars(id).is(CardType::Land)).count();
    g.end_sentence();
    if lands > 0 {
        g.gain_life(item.controller, lands as i32);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(TAP, mill_two_gain_life_for_each_land, "{T}: Mill two cards. You gain 1 life for each land card milled this way.")],
    statics: &[
        static_ability(
            Layer::Type,
            lands_you_control_and_land_cards_you_own,
            add_desert,
            "Lands you control and land cards you own that aren't on the battlefield are Deserts in addition to their other types.",
        )
        .everywhere(),
        static_ability(
            Layer::Ability,
            statics::your_lands,
            statics::grant_delayed_ability,
            "Lands you control have \"{T}: Add one mana of any color.\"",
        ),
    ],
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    ..oracle::DUNE_CHANTER
};
