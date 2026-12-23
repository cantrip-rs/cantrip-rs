use cantrip_api::*;
use cantrip_mechanics::{effects, evoke, targets};
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

fn white_card(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).colors.has(q.words(asker.source).color(Color::White))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        evoke::sacrifice_trigger("When Solitude enters, if its evoke cost was paid, its controller sacrifices it."),
        triggered(THIS_ENTERS, effects::exile_first_target_its_controller_gains_its_power, "When Solitude enters, exile up to one other target creature. That creature's controller gains life equal to its power.")
            .targets(&[up_to_one(targets::other_creature_filter)]),
    ],
    // Evoke: exile a white card from your hand rather than pay this spell's mana cost (CR 118.9).
    ways: &[evoke::way(evoke::exile_from_hand(white_card), "Evoke - Exile a white card from your hand")],
    ..oracle::SOLITUDE
};
