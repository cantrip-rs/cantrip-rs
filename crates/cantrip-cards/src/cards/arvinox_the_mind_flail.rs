use cantrip_api::*;
use cantrip_mechanics::{impending, library, triggers};
use cantrip_oracle as oracle;

/// "Unless you control three or more permanents you don't own" (CR 108.3, 110.2): any permanents, counted by their controller now.
fn fewer_than_three_permanents_you_dont_own(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let you = q.controller(source);
    source == affected && q.state().battlefield().iter().filter(|&&id| q.controller(id) == you && q.state().obj(id).owner != you).count() < 3
}

/// "Exile the bottom card of each opponent's library face down. For as long as those cards remain exiled, you may look at them, you
/// may cast permanent spells from among them, and you may spend mana as though it were mana of any color to cast those spells" (CR
/// 406.3, 601.3, 609.4b): the cards leave together, an empty library giving none. No land is played by it: a land is not cast.
fn exile_the_bottom_card_of_each_opponents_library(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let opponents: Vec<PlayerId> = g.state().opponents(you).collect();
    let cards: Vec<ObjectId> = opponents.into_iter().filter_map(|p| g.state().zone(Zone::library(p)).last().copied()).collect();
    library::exile_face_down_may_look_and_play(g, &cards, you, PlayGrant { any_color: true, spells: SpellsAllowed::Permanent, ..PlayGrant::CAST });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Type,
        fewer_than_three_permanents_you_dont_own,
        impending::not_a_creature,
        "Arvinox isn't a creature unless you control three or more permanents you don't own.",
    )],
    abilities: &[triggered(
        triggers::YOUR_END_STEP,
        exile_the_bottom_card_of_each_opponents_library,
        "At the beginning of your end step, exile the bottom card of each opponent's library face down. For as long as those cards remain exiled, you may look at them, you may cast permanent spells from among them, and you may spend mana as though it were mana of any color to cast those spells.",
    )],
    ..oracle::ARVINOX_THE_MIND_FLAIL
};
