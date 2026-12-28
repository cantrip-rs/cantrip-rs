use cantrip_api::*;
use cantrip_mechanics::{effects, tokens};
use cantrip_oracle as oracle;

/// "[A] tapped creature you control", untapped as a cost (CR 118.3, 701.26b): no {Q} of its own, so one that came in this turn may be
/// (CR 302.6), and one tapped for mana while paying may be too (the ruling of 2022-04-29), the Fountain itself, a creature, among them,
/// its {T} paid first (CR 601.2h). One with a stun counter pays by losing it (CR 118.11, 122.1d), and one that can't become untapped
/// doesn't pay. That it is tapped is `untap_tapped`'s to ask, as the payment stands by then.
fn creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    q.chars(id).is(CardType::Creature) && q.controller(id) == asker.controller
}

/// "Create a 1/1 green and white Citizen creature token."
fn create_a_citizen(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CITIZEN, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{W}, {T}").and(untap_tapped(1, creature_you_control)),
            create_a_citizen,
            "{W}, {T}, Untap a tapped creature you control: Create a 1/1 green and white Citizen creature token.",
        ),
        ability(cost("{W}{W}, {T}").and(untap_tapped(2, creature_you_control)), effects::draw_a_card, "{W}{W}, {T}, Untap two tapped creatures you control: Draw a card."),
        ability(
            cost("{W}{W}{W}{W}{W}, {T}").and(untap_tapped(15, creature_you_control)),
            effects::you_win_the_game,
            "{W}{W}{W}{W}{W}, {T}, Untap fifteen tapped creatures you control: You win the game.",
        ),
    ],
    ..oracle::HALO_FOUNTAIN
};

pub static EXTRA: &[&CardDef] = &[&tokens::CITIZEN];
