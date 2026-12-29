use cantrip_api::*;
use cantrip_mechanics::effects::plus_one_counter_on_this;
use cantrip_mechanics::history::you_gained_life_this_turn;
use cantrip_mechanics::triggers::EACH_END_STEP;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Whenever you cast a Cat, Dog, or Hero spell" (CR 603.2): one trigger for a spell of any of the three subtypes, however many
/// of them it is, since one cast is one event (CR 603.2c). Judged on the spell as it is on the stack (CR 601.2i).
fn when_you_cast_cat_dog_or_hero(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::SpellCast { spell, player, .. } = event else { return None };
    let words = q.words(asker.source);
    let chars = q.chars(*spell);
    let wanted = [Subtype::Cat, Subtype::Dog, Subtype::Hero];
    if asker.controller == *player && wanted.into_iter().any(|s| chars.has_subtype(words.subtype(s))) {
        return Fired::about(Target::Object(*spell));
    }
    None
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, when_you_cast_cat_dog_or_hero),
            tokens::create_a_food_token,
            "Whenever you cast a Cat, Dog, or Hero spell, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")",
        ),
        // "At the beginning of each end step, if you gained life this turn, put a +1/+1 counter on Lucky." (CR 603.4): the intervening
        // "if" is checked as the step begins and again on resolution; the counter goes on Lucky itself (CR 122.1).
        triggered(
            EACH_END_STEP,
            plus_one_counter_on_this,
            "At the beginning of each end step, if you gained life this turn, put a +1/+1 counter on Lucky.",
        )
        .condition(you_gained_life_this_turn),
    ],
    ..oracle::LUCKY_THE_PIZZA_DOG
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
