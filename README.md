# nbt2

NBT and SNBT library prioritizing vanilla-parity and multi-version compatibility.

### Versioning

Fixes to vanilla-parity will be considered patches even if they cause parsers to stop 
accepting some input.  
- This includes changing the values of the built-in NBT/SNBT encode/decode options if
  deviations from vanilla are found.

Any API change will lead to a bump in the major version, these will happen as frequently 
as needed in order to maintain vanilla-parity and multi-version compatibility.

### On serde

serde is not currently supported and not considered a priority, but merge requests to 
introduce it under a feature flag may be accepted depending on quality.

### Contributing

Strictly no LLMs or other forms of generative artificial intelligence should be used
for any form of contributions including issues and especially merge requests.
