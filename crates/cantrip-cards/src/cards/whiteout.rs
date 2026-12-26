use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "All creatures lose flying until end of turn." (CR 611.2a, 611.2c).
fn all_creatures_lose_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_where_lose_until_end_of_turn(g, item, Keywords::of(&[Keyword::Flying]), |_| true);
    Ok(())
}

/// "Sacrifice a snow land" (CR 205.4g): a land with the snow supertype.
fn snow_land(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    q.chars(id).supertypes.snow && q.chars(id).is(CardType::Land)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], all_creatures_lose_flying),
    abilities: &[
        ability(
                sacrifice(1, snow_land),
                effects::return_this_to_hand,
                "Sacrifice a snow land: Return this card from your graveyard to your hand.",
            )
            .from(ZoneKind::Graveyard),
    ],
    ..oracle::WHITEOUT
};
