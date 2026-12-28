.PHONY: db-up db-down migrate prepare seed run check dev dev-backend dev-frontend

db-up db-down migrate prepare seed run check dev dev-backend dev-frontend:
	@sh dev/local.sh $@
