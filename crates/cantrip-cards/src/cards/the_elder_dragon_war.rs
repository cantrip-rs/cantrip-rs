use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// I: "This Saga deals 2 damage to each creature and each opponent." (CR 608.2c, 120.2): every creature on the battlefield and
/// every opponent as the chapter resolves, all dealt together (CR 120.3). The Saga is the source.
fn chapter_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut hits: Vec<(ObjectId, Target, u32)> = effects::creatures_on_the_battlefield(g).into_iter().map(|id| (item.object, Target::Object(id), 2)).collect();
    hits.extend(g.state().opponents(item.controller).map(|p| (item.object, Target::Player(p), 2)));
    g.damage_together(&hits);
    Ok(())
}

/// II: "Discard any number of cards, then draw that many cards."
fn chapter_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::discard_any_number_then_draw(g, item.controller, item.object)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, chapter_one, "I \u{2014} This Saga deals 2 damage to each creature and each opponent."),
        chapter(2, chapter_two, "II \u{2014} Discard any number of cards, then draw that many cards."),
        chapter(3, tokens::create_a_dragon_4_4, "III \u{2014} Create a 4/4 red Dragon creature token with flying."),
    ],
    ..oracle::THE_ELDER_DRAGON_WAR
};

pub static EXTRA: &[&CardDef] = &[&tokens::DRAGON_4_4];
