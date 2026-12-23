use cantrip_api::*;
use cantrip_mechanics::haunt::{self, THE_CREATURE_THIS_CARD_HAUNTS_DIES};
use cantrip_mechanics::{destroy_target, targets, tokens};
use cantrip_oracle as oracle;

/// "Target nonwhite, nonblack creature" (CR 115.1), the colors read through the words of the card's text (CR 612).
fn nonwhite_nonblack_creature(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t)
        && matches!(t, Target::Object(id) if {
            let (colors, words) = (q.chars(id).colors, q.words(asker.source));
            !colors.has(words.color(Color::White)) && !colors.has(words.color(Color::Black))
        })
}

fn destroy_it_and_create_a_spirit(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_target(g, item, 0);
    tokens::create_a_white_flying_spirit(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(nonwhite_nonblack_creature)], destroy_it_and_create_a_spirit),
    abilities: &[
        haunt::spell_trigger("Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target creature.)"),
        triggered(THE_CREATURE_THIS_CARD_HAUNTS_DIES, destroy_it_and_create_a_spirit, "When the creature this card haunts dies, destroy target nonwhite, nonblack creature. Create a 1/1 white Spirit creature token with flying.")
            .targets(&[target(nonwhite_nonblack_creature)]),
    ],
    ..oracle::SEIZE_THE_SOUL
};

pub static EXTRA: &[&CardDef] = &[&tokens::WHITE_FLYING_SPIRIT];
