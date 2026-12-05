using Cantrip.Protocol;
using Cantrip.Server.Rules;
using MessagePack;
using Xunit;

namespace Cantrip.Server.Tests;

public sealed class RetargetProtocolTests
{
    [Fact]
    public void Keeping_the_original_target_survives_both_wire_encodings()
    {
        PromptPayload prompt = new ChooseTargetPromptMessage
        {
            Player = 1, Optional = true, Count = 1, KeepOriginal = true,
            Text = "Target 1 (Sea Sprite). Choose a new target or none to keep the current one.",
        };
        var json = Assert.IsType<ChooseTargetPromptMessage>(ProtocolJson.Deserialize<PromptPayload>(ProtocolJson.Serialize(prompt)));
        var packed = Assert.IsType<ChooseTargetPromptMessage>(MessagePackSerializer.Deserialize<PromptPayload>(MessagePackSerializer.Serialize(prompt)));
        Assert.True(json.KeepOriginal);
        Assert.True(packed.KeepOriginal);
        Assert.Equal(json.Text, packed.Text);
    }

    /// <summary>
    /// What a copy being made copies (CR 707.10c) reaches the client from the host's JSON, by its name, and through the
    /// client's MessagePack, so a page words the targets as the copy's.
    /// </summary>
    [Theory]
    [InlineData("Spell", CopyOfView.Spell)]
    [InlineData("ActivatedAbility", CopyOfView.ActivatedAbility)]
    [InlineData("TriggeredAbility", CopyOfView.TriggeredAbility)]
    public void What_a_copy_copies_survives_both_wire_encodings(string sent, CopyOfView copyOf)
    {
        string host = $$"""{"$type":"ChooseTargetPromptMessage","Player":1,"Ability":7,"Source":7,"Text":"","Candidates":[],"Optional":true,"Count":1,"Targeted":true,"Minimum":0,"AnyNumber":false,"ForPlayer":0,"MaximumTotalManaValue":null,"ManaValues":[],"Words":[],"Verdict":null,"KeepOriginal":true,"CopyOf":"{{sent}}"}""";
        var json = Assert.IsType<ChooseTargetPromptMessage>(ProtocolJson.Deserialize<PromptPayload>(host));
        var packed = Assert.IsType<ChooseTargetPromptMessage>(MessagePackSerializer.Deserialize<PromptPayload>(MessagePackSerializer.Serialize<PromptPayload>(json)));
        Assert.Equal(copyOf, json.CopyOf);
        Assert.Equal(copyOf, packed.CopyOf);
        Assert.Equal(CopyOfView.None, new ChooseTargetPromptMessage().CopyOf);
    }
}
