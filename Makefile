.PHONY: db-up db-down migrate run check

db-up db-down migrate run check:
	@sh dev/local.sh $@
