use cantrip_api::*;
use cantrip_mechanics::{effects, lands, library, tokens, triggers};
use cantrip_oracle as oracle;

/// "Create a 5/5 black Demon creature token with flying, then mill two cards. If two cards that share all their card types were
/// milled this way, sacrifice this enchantment." (CR 701.17a, 205.2a): the two have exactly the same card types, kindred among them;
/// an artifact creature and a creature don't. A split card has the types of both halves (CR 709.4c).
fn demon_then_mill(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_a_demon(g, item)?;
    g.end_sentence();
    let milled = g.mill(item.controller, 2);
    g.end_sentence();
    if library::two_milled_cards_share(&milled, |a, b| g.chars(a).types == g.chars(b).types) {
        effects::sacrifice_self(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ATTACKS, triggers::one_or_more_of_subtype_you_control_attack_a_player::<{ lands::sub(Subtype::Demon) }>),
            effects::draw_a_card_and_lose_1_life,
            "Whenever one or more Demons you control attack a player, you draw a card and lose 1 life.",
        )
        .once_per_batch()
        .batch_by_data(),
        triggered(
            triggers::YOUR_END_STEP,
            demon_then_mill,
            "At the beginning of your end step, create a 5/5 black Demon creature token with flying, then mill two cards. If two cards that share all their card types were milled this way, sacrifice this enchantment.",
        ),
    ],
    ..oracle::DEMONIC_COVENANT
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEMON];
