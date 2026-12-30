use cantrip_api::*;
use cantrip_mechanics::{discard_chosen, lands, tokens, triggers};
use cantrip_oracle as oracle;

/// "Draw that many cards, then discard that many cards. You gain that much life." (CR 121.1, 701.9, 119.3): the number of Zombies you
/// attacked with, those that have left since included, and the same for all three whatever was drawn or discarded (the rulings).
fn draw_discard_and_gain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let many = g.event_objects(item).len() as u32;
    g.draw(you, many);
    g.end_sentence();
    discard_chosen(g, you, item.object, many)?;
    g.end_sentence();
    g.gain_life(you, many as i32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::you_attack_with_a_creature_of_subtype::<{ lands::sub(Subtype::Zombie) }>),
            draw_discard_and_gain,
            "Whenever you attack with one or more Zombies, draw that many cards, then discard that many cards. You gain that much life.",
        )
        .once_per_batch(),
        ability(
            cost("{2}").and(exile_from_graveyard(2)),
            tokens::create_a_tapped_zombie,
            "{2}, Exile two cards from your graveyard: Create a tapped 2/2 black Zombie creature token.",
        ),
    ],
    ..oracle::VARINA_LICH_QUEEN
};

pub static EXTRA: &[&CardDef] = &[&tokens::ZOMBIE];
