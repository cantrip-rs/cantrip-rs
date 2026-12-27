use cantrip_api::*;
use cantrip_mechanics::{lands, statics, tokens, triggers};
use cantrip_oracle as oracle;

const STOLEN_CREATURES: &str = "Each creature you control but don't own gets +2/+2, has menace and deathtouch, and is a Pirate in addition to its other types.";

fn have_menace_and_deathtouch(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Menace).with(Keyword::Deathtouch);
}

/// "Whenever you cast a noncreature spell you don't own" (CR 108.3, 601.2i).
fn you_cast_a_noncreature_spell_you_dont_own(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, .. } = event else { return None };
    triggers::you_cast_a_spell_you_dont_own(q, me, event).filter(|_| !q.chars(*spell).is(CardType::Creature))
}

fn create_two_tapped_treasures(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_tapped(g, item.controller, &tokens::TREASURE, 2)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_noncreature_spell_you_dont_own),
        create_two_tapped_treasures,
        "Whenever you cast a noncreature spell you don't own, create two tapped Treasure tokens.",
    )],
    statics: &[
        static_ability(Layer::Type, statics::your_creatures_you_dont_own, statics::also_a::<{ lands::sub(Subtype::Pirate) }>, STOLEN_CREATURES),
        // CR 613.6: the one effect goes on in the later layers for the creatures it began with.
        static_ability(Layer::Ability, statics::your_creatures_you_dont_own, have_menace_and_deathtouch, STOLEN_CREATURES).continues(),
        static_ability(Layer::PtModify, statics::your_creatures_you_dont_own, statics::plus_pt::<2, 2>, STOLEN_CREATURES).continues(),
    ],
    ..oracle::DON_ANDRES_THE_RENEGADE
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
